mod prebuilt;

use crate::script::sdk_env;
use crate::sys::tools::ToolService;
use niupanel_common::config::Config;
use niupanel_common::error::{AppError, Result};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use tokio::sync::mpsc::UnboundedSender;
use tracing::{debug, info};

const DEFAULT_PYPI_INDEX_URL: &str = "https://pypi.tuna.tsinghua.edu.cn/simple";
static VENV_REPAIR_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

#[derive(Debug, Clone)]
pub struct PythonEnvironment {
    pub venv_path: PathBuf,
    pub python_executable: PathBuf,
    pub mirrors: HashMap<String, String>,
}

impl PythonEnvironment {
    fn pip_cache_dir() -> PathBuf {
        absolute_config_path(
            Config::global()
                .runtimes_dir
                .join("python")
                .join("pip-cache"),
        )
    }

    /// 构造标准 Python / pip 运行时环境变量，兼容旧的 UV_* 镜像键名。
    fn get_python_envs(
        custom_mirrors: Option<&HashMap<String, String>>,
    ) -> HashMap<String, String> {
        let mut envs = HashMap::new();

        let python_mirror = custom_mirrors
            .and_then(|mirrors| {
                mirrors
                    .get("PYTHON_INSTALL_MIRROR")
                    .or_else(|| mirrors.get("UV_PYTHON_INSTALL_MIRROR"))
            })
            .map(String::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .unwrap_or(prebuilt::DEFAULT_PYTHON_INSTALL_MIRROR)
            .to_string();

        let index_url = custom_mirrors
            .and_then(|mirrors| {
                mirrors
                    .get("PIP_INDEX_URL")
                    .or_else(|| mirrors.get("UV_INDEX_URL"))
            })
            .map(String::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .unwrap_or(DEFAULT_PYPI_INDEX_URL)
            .to_string();

        envs.insert("PYTHON_INSTALL_MIRROR".to_string(), python_mirror);
        envs.insert("PIP_INDEX_URL".to_string(), index_url);
        envs.insert(
            "PIP_CACHE_DIR".to_string(),
            Self::pip_cache_dir().to_string_lossy().to_string(),
        );
        envs.insert("PIP_DISABLE_PIP_VERSION_CHECK".to_string(), "1".to_string());
        envs.insert("PIP_NO_COLOR".to_string(), "1".to_string());
        envs.insert("PIP_PROGRESS_BAR".to_string(), "off".to_string());
        envs.insert("NO_COLOR".to_string(), "1".to_string());
        envs.insert("PYTHONUNBUFFERED".to_string(), "1".to_string());

        envs
    }

    fn venv_python_path(venv_path: &Path) -> PathBuf {
        #[cfg(windows)]
        {
            venv_path.join("Scripts").join("python.exe")
        }
        #[cfg(not(windows))]
        {
            venv_path.join("bin").join("python")
        }
    }

    fn venv_pip_bin_path(venv_path: &Path) -> PathBuf {
        #[cfg(windows)]
        {
            venv_path.join("Scripts").join("pip.exe")
        }
        #[cfg(not(windows))]
        {
            venv_path.join("bin").join("pip")
        }
    }

    pub async fn new(
        venv_path: PathBuf,
        python_version_request: Option<&str>,
        mirrors: Option<HashMap<String, String>>,
    ) -> Result<Self> {
        let venv_path = absolute_config_path(venv_path);
        debug!(
            "Ensuring Python virtual environment at: {}",
            venv_path.display()
        );

        let env_vars = Self::get_python_envs(mirrors.as_ref());
        let python_mirror = env_vars
            .get("PYTHON_INSTALL_MIRROR")
            .map(String::as_str)
            .unwrap_or(prebuilt::DEFAULT_PYTHON_INSTALL_MIRROR);

        if !venv_path.exists() {
            if let Some(parent) = venv_path.parent() {
                tokio::fs::create_dir_all(parent)
                    .await
                    .map_err(AppError::Io)?;
            }
            let interpreter =
                prebuilt::ensure_interpreter(python_version_request, python_mirror, None).await?;
            info!("Creating virtual environment...");
            let venv_path_str = venv_path.to_string_lossy().to_string();
            let result = ToolService::run_checked(
                &interpreter,
                &["-m", "venv", venv_path_str.as_str()],
                None,
                Some(&env_vars),
                "python -m venv",
            )
            .await;
            if let Err(error) = result {
                let _ = tokio::fs::remove_dir_all(&venv_path).await;
                return Err(error);
            }
        } else if !Self::venv_python_path(&venv_path).exists() {
            let _repair_guard = VENV_REPAIR_LOCK.lock().await;
            if !Self::venv_python_path(&venv_path).exists() {
                info!(
                    "Python executable missing/broken in legacy venv {}; repairing with standalone Python runtime...",
                    venv_path.display()
                );
                repair_venv_with_standalone_unlocked(
                    &venv_path,
                    python_version_request,
                    python_mirror,
                    &env_vars,
                    None,
                )
                .await?;
            }
        }

        let python_executable = Self::venv_python_path(&venv_path);

        if !python_executable.exists() {
            return Err(AppError::PythonEnv(format!(
                "Python executable not found at expected path: {}",
                python_executable.display()
            )));
        }

        debug!("Using Python environment at: {}", venv_path.display());

        Ok(Self {
            venv_path,
            python_executable,
            mirrors: env_vars,
        })
    }

    pub async fn create(
        venv_path: PathBuf,
        python_version_request: Option<&str>,
        sender: UnboundedSender<String>,
        mirrors: Option<HashMap<String, String>>,
    ) -> Result<()> {
        let venv_path = absolute_config_path(venv_path);
        if venv_path.exists() {
            let _ = sender.send("Environment directory already exists.".to_string());
            return Ok(());
        }

        if let Some(parent) = venv_path.parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .map_err(AppError::Io)?;
        }

        let envs = Self::get_python_envs(mirrors.as_ref());
        let python_mirror = envs
            .get("PYTHON_INSTALL_MIRROR")
            .map(String::as_str)
            .unwrap_or(prebuilt::DEFAULT_PYTHON_INSTALL_MIRROR);

        let interpreter =
            prebuilt::ensure_interpreter(python_version_request, python_mirror, Some(&sender))
                .await?;

        info!("Creating virtual environment...");
        let _ = sender.send("Creating Python virtual environment...".to_string());

        let args = vec![
            "-m".to_string(),
            "venv".to_string(),
            venv_path.to_string_lossy().to_string(),
        ];

        let result = ToolService::run_streaming(
            &interpreter,
            &args,
            None,
            Some(&envs),
            "python -m venv",
            sender,
        )
        .await;
        if let Err(error) = result {
            let _ = tokio::fs::remove_dir_all(&venv_path).await;
            return Err(error);
        }

        Ok(())
    }

    fn has_pip_installed(&self) -> bool {
        has_pip_installed_at(&self.venv_path)
    }

    async fn ensure_pip(&self, sender: Option<&UnboundedSender<String>>) -> Result<()> {
        if self.has_pip_installed() {
            return Ok(());
        }
        let _repair_guard = VENV_REPAIR_LOCK.lock().await;
        if self.has_pip_installed() {
            return Ok(());
        }
        if let Some(tx) = sender {
            let _ = tx.send("Bootstrapping pip in virtual environment...".to_string());
        }
        info!(
            "Bootstrapping pip in legacy virtual environment: {}",
            self.venv_path.display()
        );
        let mut envs = self.mirrors.clone();
        envs.insert(
            "VIRTUAL_ENV".to_string(),
            self.venv_path.to_string_lossy().to_string(),
        );
        let ensurepip_result = ToolService::run_checked(
            &self.python_executable,
            &["-m", "ensurepip", "--upgrade"],
            None,
            Some(&envs),
            "python -m ensurepip --upgrade",
        )
        .await;
        if let Err(error) = ensurepip_result {
            info!(
                "ensurepip failed for legacy venv {} ({error}); migrating to managed standalone Python runtime...",
                self.venv_path.display()
            );
            if let Some(tx) = sender {
                let _ = tx.send(
                    "Legacy venv lacks ensurepip; migrating to managed standalone Python runtime (preserving installed packages)..."
                        .to_string(),
                );
            }
            let python_mirror = self
                .mirrors
                .get("PYTHON_INSTALL_MIRROR")
                .map(String::as_str)
                .unwrap_or(prebuilt::DEFAULT_PYTHON_INSTALL_MIRROR);
            repair_venv_with_standalone_unlocked(
                &self.venv_path,
                None,
                python_mirror,
                &self.mirrors,
                sender,
            )
            .await?;
        }
        Ok(())
    }

    pub async fn install_requirements(
        &self,
        requirements_content: &str,
        upgrade: bool,
        sender: UnboundedSender<String>,
    ) -> Result<()> {
        if requirements_content.trim().is_empty() {
            return Ok(());
        }

        let packages = Self::parse_requirement_entries(requirements_content);

        if packages.is_empty() {
            return Ok(());
        }

        let can_fast_filter = packages.iter().all(|pkg| Self::is_plain_package_name(pkg));
        let missing_packages: Vec<String> = if !upgrade && can_fast_filter {
            self.filter_missing_packages(&packages, &sender).await
        } else {
            if !can_fast_filter {
                let _ = sender.send(
                    "[Python] Requirement contains constraints or options, using pip resolution."
                        .to_string(),
                );
            }
            packages
        };

        if missing_packages.is_empty() {
            return Ok(());
        }

        self.install_packages(&missing_packages, upgrade, sender)
            .await
    }

    pub async fn sync_requirements(
        &self,
        requirements_content: &str,
        sender: UnboundedSender<String>,
    ) -> Result<()> {
        if requirements_content.trim().is_empty() {
            return Ok(());
        }

        let packages = Self::parse_requirement_entries(requirements_content);

        if packages.is_empty() {
            return Ok(());
        }

        self.install_packages(&packages, false, sender).await
    }

    fn parse_requirement_entries(requirements_content: &str) -> Vec<String> {
        requirements_content
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .map(ToString::to_string)
            .collect()
    }

    fn is_plain_package_name(requirement: &str) -> bool {
        let trimmed = requirement.trim();
        if trimmed.is_empty()
            || trimmed.starts_with('-')
            || trimmed.contains("://")
            || trimmed.starts_with('.')
            || trimmed.starts_with('/')
        {
            return false;
        }

        trimmed
            .chars()
            .next()
            .is_some_and(|ch| ch.is_ascii_alphanumeric())
            && trimmed
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' || ch == '.')
    }

    /// 通过文件系统检查，过滤出尚未安装的包
    /// 检查 venv/lib/python*/site-packages/<pkg_name> 是否存在
    async fn filter_missing_packages(
        &self,
        packages: &[String],
        sender: &UnboundedSender<String>,
    ) -> Vec<String> {
        let lib_dir = self.venv_path.join("lib");

        let site_packages_dir = std::fs::read_dir(&lib_dir).ok().and_then(|entries| {
            entries
                .filter_map(|e| e.ok())
                .filter(|e| e.file_name().to_string_lossy().starts_with("python"))
                .map(|e| e.path().join("site-packages"))
                .find(|p| p.exists())
        });

        let Some(site_packages) = site_packages_dir else {
            return packages.to_vec();
        };

        let mut missing = Vec::new();
        for pkg in packages {
            let pkg_base = pkg
                .split(|c| c == '>' || c == '<' || c == '=' || c == '!' || c == '[')
                .next()
                .unwrap_or(pkg)
                .trim();
            let normalized = pkg_base.replace('-', "_").to_lowercase();

            let pkg_dir = site_packages.join(&normalized);
            let dist_info_pattern = format!("{}-", normalized);
            let installed_via_dist = std::fs::read_dir(&site_packages)
                .ok()
                .map(|entries| {
                    entries.filter_map(|e| e.ok()).any(|e| {
                        let name = e.file_name().to_string_lossy().to_lowercase();
                        name.starts_with(&dist_info_pattern) && name.ends_with(".dist-info")
                    })
                })
                .unwrap_or(false);

            if pkg_dir.exists() || installed_via_dist {
                debug!(
                    "Python Package '{}' already installed (found in site-packages), skipping.",
                    pkg
                );
                let _ = sender.send(format!(
                    "[Python] Package '{}' already installed, skipping.",
                    pkg
                ));
            } else {
                missing.push(pkg.clone());
            }
        }
        missing
    }

    pub async fn install_packages(
        &self,
        packages: &[String],
        upgrade: bool,
        sender: UnboundedSender<String>,
    ) -> Result<()> {
        if packages.is_empty() {
            return Ok(());
        }

        self.ensure_pip(Some(&sender)).await?;

        let action = if upgrade { "Upgrading" } else { "Installing" };
        let pkg_str = packages.join(" ");
        debug!("{} packages: {} ...", action, pkg_str);
        let _ = sender.send(format!("{} packages: {} ...", action, pkg_str));

        let mut args = vec![
            "-m".to_string(),
            "pip".to_string(),
            "install".to_string(),
            "--disable-pip-version-check".to_string(),
            "--no-input".to_string(),
        ];

        if upgrade {
            args.push("--upgrade".to_string());
        }

        args.extend_from_slice(packages);

        let mut envs = self.mirrors.clone();
        envs.insert("PYTHONUNBUFFERED".to_string(), "1".to_string());
        envs.insert(
            "VIRTUAL_ENV".to_string(),
            self.venv_path.to_string_lossy().to_string(),
        );
        envs.insert("NO_COLOR".to_string(), "1".to_string());
        envs.insert("TERM".to_string(), "dumb".to_string());

        let desc = format!("pip install {}", pkg_str);

        ToolService::run_streaming(
            &self.python_executable,
            &args,
            None,
            Some(&envs),
            &desc,
            sender,
        )
        .await?;

        Ok(())
    }

    #[allow(dead_code)]
    pub async fn uninstall_package(
        &self,
        package_name: &str,
        sender: UnboundedSender<String>,
    ) -> Result<()> {
        self.ensure_pip(Some(&sender)).await?;

        info!("Uninstalling package {}...", package_name);
        let _ = sender.send(format!("Uninstalling package {}...", package_name));

        let args = vec![
            "-m".to_string(),
            "pip".to_string(),
            "uninstall".to_string(),
            "-y".to_string(),
            "--disable-pip-version-check".to_string(),
            package_name.to_string(),
        ];

        let mut envs = self.mirrors.clone();
        envs.insert(
            "VIRTUAL_ENV".to_string(),
            self.venv_path.to_string_lossy().to_string(),
        );
        envs.insert("NO_COLOR".to_string(), "1".to_string());
        envs.insert("TERM".to_string(), "dumb".to_string());

        ToolService::run_streaming(
            &self.python_executable,
            &args,
            None,
            Some(&envs),
            "pip uninstall",
            sender,
        )
        .await?;

        Ok(())
    }

    pub async fn list_packages(&self) -> Result<String> {
        self.ensure_pip(None).await?;

        let mut envs = self.mirrors.clone();
        envs.insert(
            "VIRTUAL_ENV".to_string(),
            self.venv_path.to_string_lossy().to_string(),
        );
        ToolService::run_stdout(
            &self.python_executable,
            &[
                "-m",
                "pip",
                "list",
                "--format=json",
                "--disable-pip-version-check",
            ],
            None,
            Some(&envs),
            "pip list --format=json",
        )
        .await
    }

    #[allow(dead_code)]
    pub async fn list_available_python_versions(
        mirrors: Option<HashMap<String, String>>,
    ) -> Result<String> {
        let envs = Self::get_python_envs(mirrors.as_ref());
        let python_mirror = envs
            .get("PYTHON_INSTALL_MIRROR")
            .map(String::as_str)
            .unwrap_or(prebuilt::DEFAULT_PYTHON_INSTALL_MIRROR);
        prebuilt::list_available_versions(python_mirror).await
    }

    pub async fn command(&self, script_path: &std::path::Path) -> Result<std::process::Command> {
        let mut cmd = std::process::Command::new(&self.python_executable);
        cmd.arg(script_path);

        let mut sdk_envs = HashMap::new();
        sdk_env::inject_python_sdk_path(&mut sdk_envs);
        cmd.envs(&sdk_envs);

        Ok(cmd)
    }
}

fn has_pip_installed_at(venv_path: &Path) -> bool {
    if PythonEnvironment::venv_pip_bin_path(venv_path).is_file() {
        return true;
    }
    let lib_dir = venv_path.join("lib");
    std::fs::read_dir(&lib_dir).ok().is_some_and(|entries| {
        entries
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().starts_with("python"))
            .any(|e| e.path().join("site-packages/pip").is_dir())
    })
}

fn to_major_minor(raw: &str) -> Option<String> {
    let mut s = raw.trim();
    if let Some(rest) = s.strip_prefix("venv_") {
        s = rest;
    }
    if let Some(rest) = s.strip_prefix("cpython-") {
        s = rest;
    }
    if let Some(rest) = s.strip_prefix("python") {
        s = rest;
    }
    let s = s.trim_start_matches(['-', ' ', 'v', 'V']);
    let mut parts = Vec::new();
    for segment in s.split('.') {
        let digits: String = segment.chars().take_while(|c| c.is_ascii_digit()).collect();
        if digits.is_empty() {
            break;
        }
        parts.push(digits);
        if parts.len() == 2 {
            break;
        }
    }
    match parts.as_slice() {
        [major, minor] => Some(format!("{major}.{minor}")),
        [major] => Some(major.clone()),
        _ => None,
    }
}

fn infer_venv_minor_version(venv_path: &Path, explicit_request: Option<&str>) -> Option<String> {
    if let Some(request) = explicit_request.and_then(to_major_minor) {
        return Some(request);
    }

    if let Some(name) = venv_path.file_name().and_then(|n| n.to_str())
        && let Some(stripped) = name.strip_prefix("venv_")
        && let Some(ver) = to_major_minor(stripped)
    {
        return Some(ver);
    }

    let cfg_path = venv_path.join("pyvenv.cfg");
    if let Ok(content) = std::fs::read_to_string(cfg_path) {
        for key in ["version_info", "version"] {
            for line in content.lines() {
                let Some((k, v)) = line.split_once('=') else {
                    continue;
                };
                if k.trim() == key
                    && let Some(ver) = to_major_minor(v)
                {
                    return Some(ver);
                }
            }
        }
    }

    let lib_dir = venv_path.join("lib");
    if let Ok(entries) = std::fs::read_dir(lib_dir) {
        for entry in entries.filter_map(|e| e.ok()) {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name.starts_with("python")
                && let Some(ver) = to_major_minor(&name)
            {
                return Some(ver);
            }
        }
    }

    None
}

#[cfg(unix)]
fn is_python_bin_entry(name: &str) -> bool {
    if matches!(name, "python" | "python3") {
        return true;
    }
    name.strip_prefix("python3.")
        .is_some_and(|rest| !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit()))
}

fn remove_stale_venv_python_bins(venv_path: &Path) -> Result<()> {
    #[cfg(unix)]
    {
        let bin_dir = venv_path.join("bin");
        let entries = match std::fs::read_dir(&bin_dir) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(AppError::Io(error)),
        };
        for entry in entries.filter_map(|e| e.ok()) {
            let name = entry.file_name();
            let Some(name_str) = name.to_str() else {
                continue;
            };
            if !is_python_bin_entry(name_str) {
                continue;
            }
            let path = entry.path();
            if let Ok(meta) = std::fs::symlink_metadata(&path)
                && (meta.file_type().is_symlink() || meta.file_type().is_file())
            {
                std::fs::remove_file(&path).map_err(AppError::Io)?;
            }
        }
    }
    #[cfg(not(unix))]
    let _ = venv_path;
    Ok(())
}

async fn repair_venv_with_standalone_unlocked(
    venv_path: &Path,
    version_hint: Option<&str>,
    python_mirror: &str,
    env_vars: &HashMap<String, String>,
    sender: Option<&UnboundedSender<String>>,
) -> Result<()> {
    let target_version = infer_venv_minor_version(venv_path, version_hint);
    let interpreter =
        prebuilt::ensure_interpreter(target_version.as_deref(), python_mirror, sender).await?;
    remove_stale_venv_python_bins(venv_path)?;

    let venv_path_str = venv_path.to_string_lossy().to_string();
    // Run without --clear so existing lib/python*/site-packages/ is preserved.
    ToolService::run_checked(
        &interpreter,
        &["-m", "venv", venv_path_str.as_str()],
        None,
        Some(env_vars),
        "python -m venv",
    )
    .await?;

    if !has_pip_installed_at(venv_path) {
        let mut envs = env_vars.clone();
        envs.insert("VIRTUAL_ENV".to_string(), venv_path_str);
        ToolService::run_checked(
            &PythonEnvironment::venv_python_path(venv_path),
            &["-m", "ensurepip", "--upgrade"],
            None,
            Some(&envs),
            "python -m ensurepip --upgrade",
        )
        .await?;
    }

    Ok(())
}

fn absolute_config_path(path: PathBuf) -> PathBuf {
    if path.is_absolute() {
        return path;
    }
    std::env::current_dir()
        .map(|cwd| cwd.join(&path))
        .unwrap_or(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn infers_minor_version_from_dir_name_pyvenv_cfg_and_lib_dir() {
        let root = tempfile::tempdir().unwrap();

        let explicit_dir = root.path().join("custom_env");
        std::fs::create_dir_all(&explicit_dir).unwrap();
        assert_eq!(
            infer_venv_minor_version(&explicit_dir, Some("3.12.7")).as_deref(),
            Some("3.12")
        );

        let named_dir = root.path().join("venv_3.11");
        std::fs::create_dir_all(&named_dir).unwrap();
        assert_eq!(
            infer_venv_minor_version(&named_dir, None).as_deref(),
            Some("3.11")
        );

        let cfg_dir = root.path().join("legacy_cfg");
        std::fs::create_dir_all(&cfg_dir).unwrap();
        std::fs::write(
            cfg_dir.join("pyvenv.cfg"),
            "home = /usr/bin\nversion_info = 3.13.2.final.0\n",
        )
        .unwrap();
        assert_eq!(
            infer_venv_minor_version(&cfg_dir, None).as_deref(),
            Some("3.13")
        );

        let lib_env = root.path().join("legacy_lib");
        std::fs::create_dir_all(lib_env.join("lib/python3.10/site-packages")).unwrap();
        assert_eq!(
            infer_venv_minor_version(&lib_env, None).as_deref(),
            Some("3.10")
        );
    }

    #[cfg(unix)]
    #[test]
    fn remove_stale_venv_python_bins_removes_dangling_symlinks_and_preserves_other_scripts() {
        let root = tempfile::tempdir().unwrap();
        let bin_dir = root.path().join("bin");
        let site_pkg = root.path().join("lib/python3.11/site-packages/demo");
        std::fs::create_dir_all(&bin_dir).unwrap();
        std::fs::create_dir_all(&site_pkg).unwrap();

        let dangling = bin_dir.join("python");
        let dangling3 = bin_dir.join("python3");
        let dangling311 = bin_dir.join("python3.11");
        let other = bin_dir.join("pytest");
        let marker = site_pkg.join("__init__.py");

        std::os::unix::fs::symlink("/nonexistent/python3.11", &dangling).unwrap();
        std::os::unix::fs::symlink("/nonexistent/python3.11", &dangling3).unwrap();
        std::os::unix::fs::symlink("/nonexistent/python3.11", &dangling311).unwrap();
        std::fs::write(&other, "#!/bin/sh\n").unwrap();
        std::fs::write(&marker, "").unwrap();

        remove_stale_venv_python_bins(root.path()).unwrap();

        assert!(std::fs::symlink_metadata(&dangling).is_err());
        assert!(std::fs::symlink_metadata(&dangling3).is_err());
        assert!(std::fs::symlink_metadata(&dangling311).is_err());
        assert!(other.is_file());
        assert!(marker.is_file());
    }
}

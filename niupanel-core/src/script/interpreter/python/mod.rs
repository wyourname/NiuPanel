mod prebuilt;

use crate::script::sdk_env;
use crate::sys::tools::ToolService;
use niupanel_common::config::Config;
use niupanel_common::error::{AppError, Result};
use std::collections::HashMap;
use std::path::PathBuf;
use tokio::sync::mpsc::UnboundedSender;
use tracing::{debug, info};

const DEFAULT_PYPI_INDEX_URL: &str = "https://pypi.tuna.tsinghua.edu.cn/simple";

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
        envs.insert("NO_COLOR".to_string(), "1".to_string());
        envs.insert("PYTHONUNBUFFERED".to_string(), "1".to_string());

        envs
    }

    fn venv_python_path(venv_path: &PathBuf) -> PathBuf {
        #[cfg(windows)]
        {
            venv_path.join("Scripts").join("python.exe")
        }
        #[cfg(not(windows))]
        {
            venv_path.join("bin").join("python")
        }
    }

    fn venv_pip_bin_path(venv_path: &PathBuf) -> PathBuf {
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

        if !venv_path.exists() {
            if let Some(parent) = venv_path.parent() {
                tokio::fs::create_dir_all(parent)
                    .await
                    .map_err(AppError::Io)?;
            }
            let python_mirror = env_vars
                .get("PYTHON_INSTALL_MIRROR")
                .map(String::as_str)
                .unwrap_or(prebuilt::DEFAULT_PYTHON_INSTALL_MIRROR);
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
        if Self::venv_pip_bin_path(&self.venv_path).is_file() {
            return true;
        }
        let lib_dir = self.venv_path.join("lib");
        std::fs::read_dir(&lib_dir).ok().is_some_and(|entries| {
            entries
                .filter_map(|e| e.ok())
                .filter(|e| e.file_name().to_string_lossy().starts_with("python"))
                .any(|e| e.path().join("site-packages/pip").is_dir())
        })
    }

    async fn ensure_pip(&self, sender: Option<&UnboundedSender<String>>) -> Result<()> {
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
        ToolService::run_checked(
            &self.python_executable,
            &["-m", "ensurepip", "--upgrade"],
            None,
            Some(&envs),
            "python -m ensurepip --upgrade",
        )
        .await?;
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

fn absolute_config_path(path: PathBuf) -> PathBuf {
    if path.is_absolute() {
        return path;
    }
    std::env::current_dir()
        .map(|cwd| cwd.join(&path))
        .unwrap_or(path)
}

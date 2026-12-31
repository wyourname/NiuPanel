use crate::script::interpreter::archive;
use niupanel_common::config::Config;
use niupanel_common::download::{DownloadOptions, download_with_resume};
use niupanel_common::error::{AppError, Result};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tokio::sync::mpsc::UnboundedSender;

pub(super) const DEFAULT_PYTHON_INSTALL_MIRROR: &str =
    "https://gh-proxy.com/https://github.com/astral-sh/python-build-standalone/releases/download/";
const FALLBACK_RELEASE_TAG: &str = "20261215";
const LEGACY_PY310_RELEASE_TAG: &str = "20261003";
const MAX_ARCHIVE_SIZE: u64 = 200 * 1024 * 1024;
const MAX_EXTRACTED_SIZE: u64 = 800 * 1024 * 1024;

pub(super) static INSTALL_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct PythonReleaseEntry {
    pub version: String,
    pub tag: String,
    pub filename: String,
    pub sha256: String,
}

pub(crate) fn python_target_triple(arch: &str, glibc: bool) -> Option<&'static str> {
    match (arch, glibc) {
        ("x86_64", true) => Some("x86_64-unknown-linux-gnu"),
        ("x86_64", false) => Some("x86_64-unknown-linux-musl"),
        ("aarch64", true) => Some("aarch64-unknown-linux-gnu"),
        ("aarch64", false) => Some("aarch64-unknown-linux-musl"),
        ("arm", true) => Some("armv7-unknown-linux-gnueabihf"),
        _ => None,
    }
}

pub(super) fn interpreters_root() -> PathBuf {
    let root = Config::global()
        .runtimes_dir
        .join("python")
        .join("interpreters");
    if root.is_absolute() {
        root
    } else {
        std::env::current_dir()
            .map(|cwd| cwd.join(&root))
            .unwrap_or(root)
    }
}

pub(super) fn normalize_python_mirror(mirror: &str) -> Result<String> {
    let trimmed = mirror.trim().trim_end_matches('/');
    let parsed = reqwest::Url::parse(trimmed)
        .map_err(|_| AppError::ValidationError("无效的 Python 运行时镜像 URL".to_string()))?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err(AppError::ValidationError(
            "Python 运行时镜像仅支持 HTTP 或 HTTPS".to_string(),
        ));
    }
    Ok(trimmed.to_string())
}

fn latest_sha256sums_url(mirror: &str) -> Option<String> {
    let trimmed = mirror.trim_end_matches('/');
    trimmed
        .strip_suffix("/releases/download")
        .map(|prefix| format!("{prefix}/releases/latest/download/SHA256SUMS"))
}

pub(crate) fn parse_sha256sums(content: &str, triple: &str) -> Vec<PythonReleaseEntry> {
    let suffix = format!("-{triple}-install_only.tar.gz");
    let mut entries = Vec::new();
    let mut seen_versions = HashSet::new();

    for line in content.lines() {
        let mut fields = line.split_whitespace();
        let Some(hash) = fields.next() else {
            continue;
        };
        let Some(raw_name) = fields.next() else {
            continue;
        };
        let filename = raw_name.trim_start_matches('*');
        if hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
            continue;
        }
        let Some(rest) = filename.strip_prefix("cpython-") else {
            continue;
        };
        let Some(version_and_tag) = rest.strip_suffix(&suffix) else {
            continue;
        };
        let Some((version, tag)) = version_and_tag.split_once('+') else {
            continue;
        };
        if !is_plain_three_part_version(version)
            || tag.is_empty()
            || !tag.bytes().all(|b| b.is_ascii_digit())
        {
            continue;
        }
        entries.push(PythonReleaseEntry {
            version: version.to_string(),
            tag: tag.to_string(),
            filename: filename.to_string(),
            sha256: hash.to_ascii_lowercase(),
        });
    }

    entries.sort_by(|left, right| {
        parse_version_tuple(&right.version)
            .cmp(&parse_version_tuple(&left.version))
            .then_with(|| right.tag.cmp(&left.tag))
    });
    entries.retain(|entry| seen_versions.insert(entry.version.clone()));
    entries
}

pub(crate) fn select_release<'a>(
    entries: &'a [PythonReleaseEntry],
    requested: Option<&str>,
) -> Option<&'a PythonReleaseEntry> {
    let normalized = requested.and_then(normalize_version_request);
    match normalized.as_deref() {
        None => entries
            .iter()
            .find(|entry| entry.version.starts_with("3.12."))
            .or_else(|| entries.first()),
        Some(req) => entries
            .iter()
            .find(|entry| entry.version == req)
            .or_else(|| {
                let prefix = format!("{req}.");
                entries
                    .iter()
                    .find(|entry| entry.version.starts_with(&prefix))
            }),
    }
}

fn normalize_version_request(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || matches!(trimmed, "default" | "venv_default" | "system") {
        return None;
    }
    let stripped = trimmed
        .strip_prefix("venv_")
        .unwrap_or(trimmed)
        .strip_prefix("cpython-")
        .unwrap_or(trimmed.strip_prefix("venv_").unwrap_or(trimmed))
        .strip_prefix("python")
        .unwrap_or(
            trimmed
                .strip_prefix("venv_")
                .unwrap_or(trimmed)
                .strip_prefix("cpython-")
                .unwrap_or(trimmed.strip_prefix("venv_").unwrap_or(trimmed)),
        )
        .trim_start_matches(['-', ' ', 'v', 'V']);
    if stripped.is_empty() {
        None
    } else {
        Some(stripped.to_string())
    }
}

fn is_plain_three_part_version(version: &str) -> bool {
    let mut count = 0usize;
    for part in version.split('.') {
        if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) {
            return false;
        }
        count += 1;
    }
    count == 3
}

fn parse_version_tuple(version: &str) -> (u64, u64, u64) {
    let mut parts = version.split('.').map(|p| p.parse::<u64>().unwrap_or(0));
    (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    )
}

fn build_http_client() -> Result<reqwest::Client> {
    reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(15))
        .build()
        .map_err(|error| AppError::Generic(error.to_string()))
}

async fn fetch_sha256sums_text(client: &reqwest::Client, url: &str) -> Result<String> {
    let response = client
        .get(url)
        .timeout(Duration::from_secs(30))
        .send()
        .await
        .map_err(|error| {
            AppError::Environment(format!("拉取 Python 校验清单失败 ({url}): {error}"))
        })?
        .error_for_status()
        .map_err(|error| {
            AppError::Environment(format!("拉取 Python 校验清单失败 ({url}): {error}"))
        })?;
    response.text().await.map_err(|error| {
        AppError::Environment(format!("读取 Python 校验清单失败 ({url}): {error}"))
    })
}

async fn fetch_catalog(
    client: &reqwest::Client,
    mirror: &str,
    triple: &str,
) -> Result<Vec<PythonReleaseEntry>> {
    if let Some(latest_url) = latest_sha256sums_url(mirror)
        && let Ok(text) = fetch_sha256sums_text(client, &latest_url).await
    {
        let entries = parse_sha256sums(&text, triple);
        if !entries.is_empty() {
            return Ok(entries);
        }
    }

    let fallback_url = format!("{mirror}/{FALLBACK_RELEASE_TAG}/SHA256SUMS");
    let text = fetch_sha256sums_text(client, &fallback_url).await?;
    let entries = parse_sha256sums(&text, triple);
    if entries.is_empty() {
        return Err(AppError::Environment(format!(
            "当前平台 ({triple}) 在 Python 发行清单中没有可用预构建包"
        )));
    }
    Ok(entries)
}

async fn fetch_legacy_py310_catalog(
    client: &reqwest::Client,
    mirror: &str,
    triple: &str,
) -> Vec<PythonReleaseEntry> {
    let url = format!("{mirror}/{LEGACY_PY310_RELEASE_TAG}/SHA256SUMS");
    match fetch_sha256sums_text(client, &url).await {
        Ok(text) => parse_sha256sums(&text, triple)
            .into_iter()
            .filter(|entry| entry.version.starts_with("3.10."))
            .collect(),
        Err(_) => Vec::new(),
    }
}

fn current_target_triple() -> Result<&'static str> {
    if std::env::consts::OS != "linux" {
        return Err(AppError::Environment(
            "NiuPanel 当前仅支持在 Linux 上自动下载 Python 预构建运行时".into(),
        ));
    }
    python_target_triple(std::env::consts::ARCH, archive::has_glibc()).ok_or_else(|| {
        AppError::Environment(format!(
            "当前平台 ({}, glibc={}) 没有受支持的 python-build-standalone 预构建包",
            std::env::consts::ARCH,
            archive::has_glibc()
        ))
    })
}

pub(super) async fn list_available_versions(mirror: &str) -> Result<String> {
    let mirror = normalize_python_mirror(mirror)?;
    let triple = current_target_triple()?;
    let client = build_http_client()?;
    let mut entries = fetch_catalog(&client, &mirror, triple).await?;
    if !entries
        .iter()
        .any(|entry| entry.version.starts_with("3.10."))
    {
        let legacy = fetch_legacy_py310_catalog(&client, &mirror, triple).await;
        entries.extend(legacy);
        entries.sort_by(|left, right| {
            parse_version_tuple(&right.version).cmp(&parse_version_tuple(&left.version))
        });
        let mut seen = HashSet::new();
        entries.retain(|entry| seen.insert(entry.version.clone()));
    }
    Ok(entries
        .into_iter()
        .map(|entry| entry.version)
        .collect::<Vec<_>>()
        .join("\n"))
}

pub(super) async fn ensure_interpreter(
    version_request: Option<&str>,
    mirror: &str,
    sender: Option<&UnboundedSender<String>>,
) -> Result<PathBuf> {
    if let Some(local) = find_local_interpreter(version_request).await {
        return Ok(local);
    }

    let _guard = INSTALL_LOCK.lock().await;
    if let Some(local) = find_local_interpreter(version_request).await {
        return Ok(local);
    }

    let mirror = normalize_python_mirror(mirror)?;
    let triple = current_target_triple()?;
    let client = build_http_client()?;

    if let Some(tx) = sender {
        let _ = tx.send(format!("Fetching Python runtime catalog ({triple})..."));
    }

    let mut entries = fetch_catalog(&client, &mirror, triple).await?;
    let mut selected = select_release(&entries, version_request).cloned();

    let requested_norm = version_request.and_then(normalize_version_request);
    if selected.is_none()
        && requested_norm
            .as_deref()
            .is_some_and(|req| req == "3.10" || req.starts_with("3.10."))
    {
        let legacy = fetch_legacy_py310_catalog(&client, &mirror, triple).await;
        entries.extend(legacy);
        entries.sort_by(|left, right| {
            parse_version_tuple(&right.version).cmp(&parse_version_tuple(&left.version))
        });
        selected = select_release(&entries, version_request).cloned();
    }

    let entry = selected.ok_or_else(|| {
        AppError::Environment(format!(
            "未找到匹配 '{}' 的预构建 Python 版本 ({triple})",
            version_request.unwrap_or("default")
        ))
    })?;

    let root = interpreters_root();
    tokio::fs::create_dir_all(&root)
        .await
        .map_err(AppError::Io)?;
    let target_dir = root.join(&entry.version);
    let target_bin = target_dir.join("bin/python3");
    if python_matches_version(&target_bin, &entry.version).await {
        return Ok(target_bin);
    }

    if let Some(tx) = sender {
        let _ = tx.send(format!(
            "Downloading Python {} ({})...",
            entry.version, entry.filename
        ));
    }

    let staging = tempfile::tempdir_in(&root).map_err(AppError::Io)?;
    let archive_path = staging.path().join(&entry.filename);
    let download_url = format!("{mirror}/{}/{}", entry.tag, entry.filename);
    download_with_resume(
        &client,
        &download_url,
        &archive_path,
        None,
        DownloadOptions {
            timeout: Some(Duration::from_secs(300)),
            retries: 3,
            max_size: Some(MAX_ARCHIVE_SIZE),
            ..DownloadOptions::default()
        },
        || false,
        |_| async {},
    )
    .await?;

    if let Some(tx) = sender {
        let _ = tx.send(format!(
            "Verifying SHA-256 and extracting Python {}...",
            entry.version
        ));
    }

    let staged_dir = staging.path().join("python");
    let extract_archive = archive_path.clone();
    let extract_dest = staged_dir.clone();
    let expected_sha256 = entry.sha256.clone();
    tokio::task::spawn_blocking(move || {
        archive::extract_verified_targz(
            &extract_archive,
            &extract_dest,
            "python",
            &expected_sha256,
            MAX_EXTRACTED_SIZE,
        )
    })
    .await
    .map_err(|error| AppError::Generic(error.to_string()))??;

    let staged_bin = staged_dir.join("bin/python3");
    if !python_matches_version(&staged_bin, &entry.version).await {
        return Err(AppError::Environment(format!(
            "预构建 Python {} 无法运行或版本不符",
            entry.version
        )));
    }

    if target_dir.exists() {
        let previous = staging.path().join("previous-python");
        tokio::fs::rename(&target_dir, &previous)
            .await
            .map_err(AppError::Io)?;
        if let Err(error) = tokio::fs::rename(&staged_dir, &target_dir).await {
            let _ = tokio::fs::rename(&previous, &target_dir).await;
            return Err(AppError::Io(error));
        }
    } else {
        tokio::fs::rename(&staged_dir, &target_dir)
            .await
            .map_err(AppError::Io)?;
    }

    if let Some(tx) = sender {
        let _ = tx.send(format!("Python {} runtime ready.", entry.version));
    }

    Ok(target_bin)
}

async fn find_local_interpreter(version_request: Option<&str>) -> Option<PathBuf> {
    let root = interpreters_root();
    let mut entries = tokio::fs::read_dir(&root).await.ok()?;
    let mut versions = Vec::new();
    while let Ok(Some(entry)) = entries.next_entry().await {
        let Ok(file_type) = entry.file_type().await else {
            continue;
        };
        if !file_type.is_dir() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        if is_plain_three_part_version(&name) {
            versions.push(name);
        }
    }
    versions.sort_by(|left, right| parse_version_tuple(right).cmp(&parse_version_tuple(left)));

    let normalized = version_request.and_then(normalize_version_request);
    let candidate = match normalized.as_deref() {
        None => versions
            .iter()
            .find(|v| v.starts_with("3.12."))
            .or_else(|| versions.first()),
        Some(req) => versions.iter().find(|v| *v == req).or_else(|| {
            let prefix = format!("{req}.");
            versions.iter().find(|v| v.starts_with(&prefix))
        }),
    }?;

    let bin = root.join(candidate).join("bin/python3");
    python_matches_version(&bin, candidate).await.then_some(bin)
}

async fn python_matches_version(python_bin: &Path, expected_version: &str) -> bool {
    if !python_bin.is_file() {
        return false;
    }
    let Ok(output) = tokio::process::Command::new(python_bin)
        .arg("--version")
        .output()
        .await
    else {
        return false;
    };
    if !output.status.success() {
        return false;
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let text = if stdout.trim().is_empty() {
        stderr.trim()
    } else {
        stdout.trim()
    };
    text.strip_prefix("Python ")
        .is_some_and(|actual| actual.trim() == expected_version)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_sha256sums() -> String {
        let h = "ab".repeat(32);
        [
            format!("{h}  cpython-3.11.18+20261215-x86_64-unknown-linux-gnu-install_only.tar.gz"),
            format!("{h}  cpython-3.12.16+20261215-x86_64-unknown-linux-gnu-install_only.tar.gz"),
            format!("{h}  cpython-3.13.18+20261215-x86_64-unknown-linux-gnu-install_only.tar.gz"),
            format!(
                "{h}  cpython-3.13.18+20261215-x86_64-unknown-linux-gnu-freethreaded-install_only.tar.gz"
            ),
            format!("{h}  cpython-3.16.0a3+20261215-x86_64-unknown-linux-gnu-install_only.tar.gz"),
            format!("{h}  cpython-3.12.16+20261215-aarch64-unknown-linux-gnu-install_only.tar.gz"),
        ]
        .join("\n")
    }

    #[test]
    fn parses_matching_stable_install_only_entries_sorted_descending() {
        let entries = parse_sha256sums(&sample_sha256sums(), "x86_64-unknown-linux-gnu");
        let versions: Vec<&str> = entries.iter().map(|e| e.version.as_str()).collect();
        assert_eq!(versions, vec!["3.13.18", "3.12.16", "3.11.18"]);
    }

    #[test]
    fn selects_exact_minor_major_and_default_versions() {
        let entries = parse_sha256sums(&sample_sha256sums(), "x86_64-unknown-linux-gnu");
        assert_eq!(select_release(&entries, None).unwrap().version, "3.12.16");
        assert_eq!(
            select_release(&entries, Some("3.13")).unwrap().version,
            "3.13.18"
        );
        assert_eq!(
            select_release(&entries, Some("3.11.18")).unwrap().version,
            "3.11.18"
        );
        assert_eq!(
            select_release(&entries, Some("v3")).unwrap().version,
            "3.13.18"
        );
        assert!(select_release(&entries, Some("3.9")).is_none());
    }

    #[test]
    fn derives_latest_sha256sums_url_for_github_and_proxy_mirrors() {
        assert_eq!(
            latest_sha256sums_url(
                "https://github.com/astral-sh/python-build-standalone/releases/download"
            )
            .as_deref(),
            Some(
                "https://github.com/astral-sh/python-build-standalone/releases/latest/download/SHA256SUMS"
            )
        );
        assert_eq!(
            latest_sha256sums_url(
                "https://gh-proxy.com/https://github.com/astral-sh/python-build-standalone/releases/download/"
            )
            .as_deref(),
            Some(
                "https://gh-proxy.com/https://github.com/astral-sh/python-build-standalone/releases/latest/download/SHA256SUMS"
            )
        );
        assert!(latest_sha256sums_url("https://mirror.example.com/python").is_none());
    }

    #[test]
    fn resolves_supported_linux_target_triples() {
        assert_eq!(
            python_target_triple("x86_64", true),
            Some("x86_64-unknown-linux-gnu")
        );
        assert_eq!(
            python_target_triple("x86_64", false),
            Some("x86_64-unknown-linux-musl")
        );
        assert_eq!(
            python_target_triple("aarch64", true),
            Some("aarch64-unknown-linux-gnu")
        );
        assert_eq!(
            python_target_triple("aarch64", false),
            Some("aarch64-unknown-linux-musl")
        );
        assert_eq!(
            python_target_triple("arm", true),
            Some("armv7-unknown-linux-gnueabihf")
        );
        assert_eq!(python_target_triple("arm", false), None);
    }
}

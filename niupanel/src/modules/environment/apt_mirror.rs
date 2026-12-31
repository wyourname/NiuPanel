use niupanel_common::error::{AppError, Result};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

const DEFAULT_APT_DIR: &str = "/etc/apt";
const DEFAULT_FALLBACK_MIRROR: &str = "https://mirrors.ustc.edu.cn/debian";
const BACKUP_SUFFIX: &str = ".niupanel.bak";

pub(super) fn detect_current_mirror() -> Result<String> {
    detect_current_mirror_in(Path::new(DEFAULT_APT_DIR))
}

pub(super) fn apply_mirror(mirror_url: &str) -> Result<()> {
    apply_mirror_in(Path::new(DEFAULT_APT_DIR), mirror_url)
}

fn derive_mirror_urls(mirror_url: &str) -> (String, String) {
    let main = mirror_url.trim().trim_end_matches('/').to_string();
    let security = if let Ok(parsed) = reqwest::Url::parse(&main)
        && parsed.host_str() == Some("deb.debian.org")
        && parsed.path().trim_end_matches('/') == "/debian"
    {
        "https://security.debian.org/debian-security".to_string()
    } else if let Some(prefix) = main.strip_suffix("/debian") {
        format!("{prefix}/debian-security")
    } else {
        main.clone()
    };
    (main, security)
}

/// Returns `Some(is_security)` for standard Debian/Ubuntu distribution repositories,
/// or `None` for third-party repositories (PPAs, Docker, NodeSource, etc.).
fn is_managed_distro_uri(uri: &str) -> Option<bool> {
    let parsed = reqwest::Url::parse(uri.trim()).ok()?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return None;
    }
    let host = parsed.host_str()?.to_ascii_lowercase();
    if matches!(
        host.as_str(),
        "download.docker.com"
            | "apt.dockerproject.org"
            | "packages.microsoft.com"
            | "deb.nodesource.com"
            | "apt.postgresql.org"
            | "dl.google.com"
            | "ppa.launchpad.net"
            | "ppa.launchpadcontent.net"
    ) {
        return None;
    }
    let path = parsed.path().trim_end_matches('/');
    match path {
        "/debian-security" => Some(true),
        "/debian" | "/ubuntu" => Some(false),
        _ => None,
    }
}

fn list_deb822_files(apt_dir: &Path) -> Vec<PathBuf> {
    let dir = apt_dir.join("sources.list.d");
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| {
            path.is_file() && path.extension().and_then(|e| e.to_str()) == Some("sources")
        })
        .collect();
    files.sort();
    files
}

fn detect_in_sources_list(content: &str) -> (Option<String>, Option<String>) {
    let mut main_uri = None;
    let mut security_uri = None;
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let Some((_kind, uri_token)) = find_sources_list_uri_span(line) else {
            continue;
        };
        let uri = &line[uri_token.0..uri_token.1];
        match is_managed_distro_uri(uri) {
            Some(false) if main_uri.is_none() => {
                main_uri = Some(uri.trim_end_matches('/').to_string());
            }
            Some(true) if security_uri.is_none() => {
                security_uri = Some(uri.trim_end_matches('/').to_string());
            }
            _ => {}
        }
    }
    (main_uri, security_uri)
}

fn detect_in_deb822(content: &str) -> (Option<String>, Option<String>) {
    let mut main_uri = None;
    let mut security_uri = None;
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let Some((key, value)) = trimmed.split_once(':') else {
            continue;
        };
        if !key.trim().eq_ignore_ascii_case("URIs") {
            continue;
        }
        for uri in value.split_whitespace() {
            match is_managed_distro_uri(uri) {
                Some(false) if main_uri.is_none() => {
                    main_uri = Some(uri.trim_end_matches('/').to_string());
                }
                Some(true) if security_uri.is_none() => {
                    security_uri = Some(uri.trim_end_matches('/').to_string());
                }
                _ => {}
            }
        }
    }
    (main_uri, security_uri)
}

fn detect_current_mirror_in(apt_dir: &Path) -> Result<String> {
    let sources_list = apt_dir.join("sources.list");
    let sources_dir = apt_dir.join("sources.list.d");
    if !sources_list.is_file() && !sources_dir.is_dir() {
        return Err(AppError::ValidationError(
            "当前系统未检测到 Debian/Ubuntu APT 软件源目录（/etc/apt）".to_owned(),
        ));
    }

    let mut fallback_security = None;

    if let Ok(content) = fs::read_to_string(&sources_list) {
        let (main, security) = detect_in_sources_list(&content);
        if let Some(uri) = main {
            return Ok(uri);
        }
        if fallback_security.is_none() {
            fallback_security = security;
        }
    }

    for path in list_deb822_files(apt_dir) {
        if let Ok(content) = fs::read_to_string(&path) {
            let (main, security) = detect_in_deb822(&content);
            if let Some(uri) = main {
                return Ok(uri);
            }
            if fallback_security.is_none() {
                fallback_security = security;
            }
        }
    }

    if let Some(security) = fallback_security {
        return Ok(security
            .strip_suffix("/debian-security")
            .map(|prefix| format!("{prefix}/debian"))
            .unwrap_or(security));
    }

    Ok(DEFAULT_FALLBACK_MIRROR.to_string())
}

fn find_sources_list_uri_span(line: &str) -> Option<(&str, (usize, usize))> {
    let mut idx = 0usize;
    let bytes = line.as_bytes();
    while idx < bytes.len() && bytes[idx].is_ascii_whitespace() {
        idx += 1;
    }
    if idx >= bytes.len() || bytes[idx] == b'#' {
        return None;
    }
    let kind_start = idx;
    while idx < bytes.len() && !bytes[idx].is_ascii_whitespace() {
        idx += 1;
    }
    let kind = &line[kind_start..idx];
    if !matches!(kind, "deb" | "deb-src") {
        return None;
    }

    loop {
        while idx < bytes.len() && bytes[idx].is_ascii_whitespace() {
            idx += 1;
        }
        if idx >= bytes.len() || bytes[idx] == b'#' {
            return None;
        }
        if bytes[idx] == b'[' {
            let close = line[idx..].find(']')?;
            idx += close + 1;
            continue;
        }
        break;
    }

    let uri_start = idx;
    while idx < bytes.len() && !bytes[idx].is_ascii_whitespace() {
        idx += 1;
    }
    (idx > uri_start).then_some((kind, (uri_start, idx)))
}

fn rewrite_sources_list(
    content: &str,
    main_mirror: &str,
    security_mirror: &str,
) -> (String, usize) {
    let trailing_newline = content.ends_with('\n');
    let mut updated_count = 0usize;
    let mut out_lines = Vec::new();

    for line in content.lines() {
        if let Some((_kind, (start, end))) = find_sources_list_uri_span(line) {
            let uri = &line[start..end];
            if let Some(is_security_uri) = is_managed_distro_uri(uri) {
                let rest_lower = line[end..].to_ascii_lowercase();
                let is_security = is_security_uri || rest_lower.contains("-security");
                let replacement = if is_security {
                    security_mirror
                } else {
                    main_mirror
                };
                updated_count += 1;
                if uri.trim_end_matches('/') != replacement {
                    let mut new_line = String::with_capacity(line.len() + replacement.len());
                    new_line.push_str(&line[..start]);
                    new_line.push_str(replacement);
                    new_line.push_str(&line[end..]);
                    out_lines.push(new_line);
                    continue;
                }
            }
        }
        out_lines.push(line.to_string());
    }

    let mut result = out_lines.join("\n");
    if trailing_newline {
        result.push('\n');
    }
    (result, updated_count)
}

fn rewrite_deb822_stanza(
    stanza: &str,
    main_mirror: &str,
    security_mirror: &str,
) -> (String, usize) {
    let mut stanza_has_security_suite = false;
    let mut stanza_enabled = true;
    for line in stanza.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if let Some((key, value)) = trimmed.split_once(':') {
            let key_lower = key.trim().to_ascii_lowercase();
            if key_lower == "suites" && value.to_ascii_lowercase().contains("-security") {
                stanza_has_security_suite = true;
            } else if key_lower == "enabled" && value.trim().eq_ignore_ascii_case("no") {
                stanza_enabled = false;
            }
        }
    }
    if !stanza_enabled {
        return (stanza.to_string(), 0);
    }

    let trailing_newline = stanza.ends_with('\n');
    let mut updated_count = 0usize;
    let mut out_lines = Vec::new();
    for line in stanza.lines() {
        if !line.trim_start().starts_with('#')
            && let Some(colon_idx) = line.find(':')
            && line[..colon_idx].trim().eq_ignore_ascii_case("URIs")
        {
            let prefix = &line[..=colon_idx];
            let value_part = &line[colon_idx + 1..];
            let leading_ws_len = value_part
                .bytes()
                .take_while(|b| b.is_ascii_whitespace())
                .count();
            let leading_ws = &value_part[..leading_ws_len];
            let mut new_tokens = Vec::new();
            let mut line_changed = false;

            for token in value_part[leading_ws_len..].split_whitespace() {
                if let Some(is_security_uri) = is_managed_distro_uri(token) {
                    let is_security = is_security_uri || stanza_has_security_suite;
                    let replacement = if is_security {
                        security_mirror
                    } else {
                        main_mirror
                    };
                    updated_count += 1;
                    if token.trim_end_matches('/') != replacement {
                        line_changed = true;
                    }
                    new_tokens.push(replacement.to_string());
                } else {
                    new_tokens.push(token.to_string());
                }
            }

            if line_changed {
                out_lines.push(format!("{prefix}{leading_ws}{}", new_tokens.join(" ")));
                continue;
            }
        }
        out_lines.push(line.to_string());
    }

    let mut result = out_lines.join("\n");
    if trailing_newline {
        result.push('\n');
    }
    (result, updated_count)
}

fn rewrite_deb822(content: &str, main_mirror: &str, security_mirror: &str) -> (String, usize) {
    let mut stanzas: Vec<String> = Vec::new();
    let mut current = String::new();
    for chunk in content.split_inclusive('\n') {
        if chunk.trim().is_empty() {
            if !current.is_empty() {
                stanzas.push(std::mem::take(&mut current));
            }
            stanzas.push(chunk.to_string());
        } else {
            current.push_str(chunk);
        }
    }
    if !current.is_empty() {
        stanzas.push(current);
    }

    let mut total_matched = 0usize;
    let mut output = String::with_capacity(content.len());
    for stanza in stanzas {
        if stanza.trim().is_empty() {
            output.push_str(&stanza);
            continue;
        }
        let (rewritten, count) = rewrite_deb822_stanza(&stanza, main_mirror, security_mirror);
        total_matched += count;
        output.push_str(&rewritten);
    }
    (output, total_matched)
}

fn map_apt_io_error(error: std::io::Error) -> AppError {
    if error.kind() == std::io::ErrorKind::PermissionDenied {
        AppError::Environment("无权修改 /etc/apt 软件源配置，请确认服务以 root 权限运行".to_owned())
    } else {
        AppError::Io(error)
    }
}

fn write_file_atomic_with_backup(path: &Path, content: &str) -> Result<()> {
    let backup_path = PathBuf::from(format!("{}{}", path.display(), BACKUP_SUFFIX));
    if !backup_path.exists() {
        fs::copy(path, &backup_path).map_err(map_apt_io_error)?;
    }
    let parent = path
        .parent()
        .ok_or_else(|| AppError::Environment("无效的 APT 配置文件路径".to_owned()))?;
    let mut temp = tempfile::NamedTempFile::new_in(parent).map_err(map_apt_io_error)?;
    temp.write_all(content.as_bytes())
        .map_err(map_apt_io_error)?;
    temp.flush().map_err(map_apt_io_error)?;
    #[cfg(unix)]
    {
        if let Ok(meta) = fs::metadata(path) {
            let _ = temp.as_file().set_permissions(meta.permissions());
        }
    }
    temp.persist(path)
        .map_err(|error| map_apt_io_error(error.error))?;
    Ok(())
}

fn apply_mirror_in(apt_dir: &Path, mirror_url: &str) -> Result<()> {
    let sources_list = apt_dir.join("sources.list");
    let sources_dir = apt_dir.join("sources.list.d");
    if !sources_list.is_file() && !sources_dir.is_dir() {
        return Err(AppError::ValidationError(
            "当前系统未检测到 Debian/Ubuntu APT 软件源目录（/etc/apt）".to_owned(),
        ));
    }

    let (main_mirror, security_mirror) = derive_mirror_urls(mirror_url);
    let mut total_matched = 0usize;

    if sources_list.is_file() {
        let content = fs::read_to_string(&sources_list).map_err(map_apt_io_error)?;
        let (rewritten, count) = rewrite_sources_list(&content, &main_mirror, &security_mirror);
        total_matched += count;
        if rewritten != content {
            write_file_atomic_with_backup(&sources_list, &rewritten)?;
        }
    }

    for path in list_deb822_files(apt_dir) {
        let content = fs::read_to_string(&path).map_err(map_apt_io_error)?;
        let (rewritten, count) = rewrite_deb822(&content, &main_mirror, &security_mirror);
        total_matched += count;
        if rewritten != content {
            write_file_atomic_with_backup(&path, &rewritten)?;
        }
    }

    if total_matched == 0 {
        return Err(AppError::ValidationError(
            "未在 /etc/apt/sources.list 或 sources.list.d/*.sources 中找到可更新的 Debian/Ubuntu 软件源"
                .to_owned(),
        ));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rewrites_traditional_debian_sources_list_and_preserves_third_party_repos() {
        let dir = tempfile::tempdir().unwrap();
        let list_path = dir.path().join("sources.list");
        let original = "\
# comment line
deb http://mirrors.ustc.edu.cn/debian bookworm main contrib non-free
deb-src [arch=amd64] http://mirrors.ustc.edu.cn/debian bookworm-updates main
deb http://mirrors.ustc.edu.cn/debian-security bookworm-security main
deb [signed-by=/etc/apt/keyrings/nodesource.gpg] https://deb.nodesource.com/node_22.x nodistro main
";
        fs::write(&list_path, original).unwrap();

        apply_mirror_in(dir.path(), "https://mirrors.tuna.tsinghua.edu.cn/debian/").unwrap();
        let updated = fs::read_to_string(&list_path).unwrap();
        assert_eq!(
            updated,
            "\
# comment line
deb https://mirrors.tuna.tsinghua.edu.cn/debian bookworm main contrib non-free
deb-src [arch=amd64] https://mirrors.tuna.tsinghua.edu.cn/debian bookworm-updates main
deb https://mirrors.tuna.tsinghua.edu.cn/debian-security bookworm-security main
deb [signed-by=/etc/apt/keyrings/nodesource.gpg] https://deb.nodesource.com/node_22.x nodistro main
"
        );
        assert!(dir.path().join("sources.list.niupanel.bak").is_file());
    }

    #[test]
    fn rewrites_deb822_sources_files_and_handles_official_debian_security() {
        let dir = tempfile::tempdir().unwrap();
        let sources_d = dir.path().join("sources.list.d");
        fs::create_dir_all(&sources_d).unwrap();
        let file_path = sources_d.join("debian.sources");
        let original = "\
Types: deb
URIs: http://mirrors.ustc.edu.cn/debian
Suites: bookworm bookworm-updates
Components: main contrib

Types: deb
URIs: http://mirrors.ustc.edu.cn/debian-security
Suites: bookworm-security
Components: main contrib

Types: deb
URIs: https://download.docker.com/linux/debian
Suites: bookworm
Components: stable
";
        fs::write(&file_path, original).unwrap();

        apply_mirror_in(dir.path(), "https://deb.debian.org/debian").unwrap();
        let updated = fs::read_to_string(&file_path).unwrap();
        assert!(
            updated
                .contains("URIs: https://deb.debian.org/debian\nSuites: bookworm bookworm-updates")
        );
        assert!(updated.contains(
            "URIs: https://security.debian.org/debian-security\nSuites: bookworm-security"
        ));
        // Third-party repo URI must remain untouched.
        assert!(updated.contains("URIs: https://download.docker.com/linux/debian"));
    }

    #[test]
    fn detects_mirror_from_sources_list_and_deb822_files() {
        let dir = tempfile::tempdir().unwrap();
        let list_path = dir.path().join("sources.list");
        fs::write(
            &list_path,
            "deb https://mirrors.aliyun.com/debian bookworm main\n",
        )
        .unwrap();
        assert_eq!(
            detect_current_mirror_in(dir.path()).unwrap(),
            "https://mirrors.aliyun.com/debian"
        );

        let dir2 = tempfile::tempdir().unwrap();
        let sources_d = dir2.path().join("sources.list.d");
        fs::create_dir_all(&sources_d).unwrap();
        fs::write(
            sources_d.join("debian.sources"),
            "Types: deb\nURIs: https://mirrors.tuna.tsinghua.edu.cn/debian/\nSuites: bookworm\n",
        )
        .unwrap();
        assert_eq!(
            detect_current_mirror_in(dir2.path()).unwrap(),
            "https://mirrors.tuna.tsinghua.edu.cn/debian"
        );
    }

    #[test]
    fn returns_clear_error_when_apt_dir_missing() {
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("missing-apt");
        assert!(detect_current_mirror_in(&missing).is_err());
        assert!(apply_mirror_in(&missing, "https://mirrors.ustc.edu.cn/debian").is_err());
    }
}

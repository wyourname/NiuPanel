use niupanel_common::error::{AppError, Result};
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};

const MAX_ARCHIVE_ENTRIES: usize = 60_000;
const MAX_SINGLE_FILE_BYTES: u64 = 300 * 1024 * 1024;

pub(crate) fn has_glibc() -> bool {
    if std::process::Command::new("getconf")
        .arg("GNU_LIBC_VERSION")
        .output()
        .is_ok_and(|output| {
            output.status.success() && String::from_utf8_lossy(&output.stdout).contains("glibc")
        })
    {
        return true;
    }

    if let Ok(output) = std::process::Command::new("ldd").arg("--version").output() {
        let combined = format!(
            "{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
        .to_ascii_lowercase();
        if combined.contains("musl") {
            return false;
        }
        if combined.contains("glibc") || combined.contains("gnu libc") {
            return true;
        }
    }

    if let Ok(entries) = std::fs::read_dir("/lib") {
        for entry in entries.flatten() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name.starts_with("ld-musl-") && name.ends_with(".so.1") {
                return false;
            }
        }
    }

    [
        "/lib64/ld-linux-x86-64.so.2",
        "/lib/ld-linux-aarch64.so.1",
        "/lib/ld-linux-armhf.so.3",
    ]
    .iter()
    .any(|loader| Path::new(loader).exists())
}

pub(crate) fn checksum_for(checksums: &str, filename: &str) -> Result<String> {
    checksums
        .lines()
        .find_map(|line| {
            let mut fields = line.split_whitespace();
            let hash = fields.next()?;
            let name = fields.next()?.trim_start_matches('*');
            (name == filename && hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()))
                .then(|| hash.to_ascii_lowercase())
        })
        .ok_or_else(|| AppError::Environment(format!("校验清单中缺少 {filename} 的 SHA-256")))
}

pub(crate) fn verify_file_sha256(path: &Path, expected_hex: &str, label: &str) -> Result<()> {
    let expected = expected_hex.trim().to_ascii_lowercase();
    if expected.len() != 64 || !expected.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(AppError::Environment(format!(
            "{label} 的 SHA-256 期望值格式无效"
        )));
    }
    let mut file = std::fs::File::open(path).map_err(AppError::Io)?;
    let mut hash = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let count = file.read(&mut buffer).map_err(AppError::Io)?;
        if count == 0 {
            break;
        }
        hash.update(&buffer[..count]);
    }
    let actual = hex::encode(hash.finalize());
    if actual != expected {
        return Err(AppError::Environment(format!(
            "{label} 下载文件 SHA-256 校验失败"
        )));
    }
    Ok(())
}

pub(crate) fn extract_verified_targz(
    archive_path: &Path,
    destination: &Path,
    expected_prefix: &str,
    expected_sha256: &str,
    max_total_bytes: u64,
) -> Result<()> {
    verify_file_sha256(archive_path, expected_sha256, expected_prefix)?;
    std::fs::create_dir_all(destination).map_err(AppError::Io)?;

    let file = std::fs::File::open(archive_path).map_err(AppError::Io)?;
    let mut archive = tar::Archive::new(flate2::read::GzDecoder::new(file));
    let mut total_bytes: u64 = 0;
    let mut entry_count: usize = 0;

    for entry in archive.entries().map_err(AppError::Io)? {
        entry_count += 1;
        if entry_count > MAX_ARCHIVE_ENTRIES {
            return Err(AppError::Environment("压缩包条目数量超过安全限制".into()));
        }

        let mut entry = entry.map_err(AppError::Io)?;
        let raw_path = entry.path().map_err(AppError::Io)?.into_owned();
        let Some(rel_path) = strip_expected_prefix(&raw_path, expected_prefix)? else {
            return Err(AppError::Environment(format!(
                "压缩包包含意外路径前缀: {}",
                raw_path.display()
            )));
        };

        let target_path = if rel_path.as_os_str().is_empty() {
            destination.to_path_buf()
        } else {
            destination.join(&rel_path)
        };

        let entry_type = entry.header().entry_type();
        match entry_type {
            tar::EntryType::Directory => {
                std::fs::create_dir_all(&target_path).map_err(AppError::Io)?;
            }
            tar::EntryType::Regular | tar::EntryType::Continuous => {
                if rel_path.as_os_str().is_empty() {
                    return Err(AppError::Environment("压缩包顶层不能是普通文件".into()));
                }
                let declared_size = entry.size();
                if declared_size > MAX_SINGLE_FILE_BYTES {
                    return Err(AppError::Environment("压缩包单文件大小超过安全限制".into()));
                }
                if let Some(parent) = target_path.parent() {
                    std::fs::create_dir_all(parent).map_err(AppError::Io)?;
                }
                let mode = entry.header().mode().unwrap_or(0o644);
                let mut target = std::fs::File::create(&target_path).map_err(AppError::Io)?;
                let mut copied: u64 = 0;
                let mut buffer = [0u8; 64 * 1024];
                loop {
                    let count = entry.read(&mut buffer).map_err(AppError::Io)?;
                    if count == 0 {
                        break;
                    }
                    copied = copied
                        .checked_add(count as u64)
                        .ok_or_else(|| AppError::Environment("压缩包大小溢出".into()))?;
                    total_bytes = total_bytes
                        .checked_add(count as u64)
                        .ok_or_else(|| AppError::Environment("压缩包解压总大小溢出".into()))?;
                    if copied > MAX_SINGLE_FILE_BYTES || total_bytes > max_total_bytes {
                        return Err(AppError::Environment("压缩包解压大小超过安全限制".into()));
                    }
                    target.write_all(&buffer[..count]).map_err(AppError::Io)?;
                }
                target.flush().map_err(AppError::Io)?;
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    let safe_mode = if (mode & 0o111) != 0 { 0o755 } else { 0o644 };
                    target
                        .set_permissions(std::fs::Permissions::from_mode(safe_mode))
                        .map_err(AppError::Io)?;
                }
                #[cfg(not(unix))]
                let _ = mode;
            }
            tar::EntryType::Symlink => {
                if rel_path.as_os_str().is_empty() {
                    return Err(AppError::Environment("压缩包顶层不能是符号链接".into()));
                }
                let link_name = entry
                    .link_name()
                    .map_err(AppError::Io)?
                    .ok_or_else(|| AppError::Environment("符号链接缺少目标".into()))?
                    .into_owned();
                if link_name.is_absolute() {
                    return Err(AppError::Environment(format!(
                        "压缩包包含绝对符号链接: {}",
                        link_name.display()
                    )));
                }
                let parent_rel = rel_path.parent().unwrap_or_else(|| Path::new(""));
                if !is_relative_link_contained(parent_rel, &link_name) {
                    return Err(AppError::Environment(format!(
                        "压缩包包含越界符号链接: {} -> {}",
                        rel_path.display(),
                        link_name.display()
                    )));
                }
                if let Some(parent) = target_path.parent() {
                    std::fs::create_dir_all(parent).map_err(AppError::Io)?;
                }
                if target_path.symlink_metadata().is_ok() {
                    let _ = std::fs::remove_file(&target_path);
                }
                #[cfg(unix)]
                {
                    std::os::unix::fs::symlink(&link_name, &target_path).map_err(AppError::Io)?;
                }
                #[cfg(not(unix))]
                {
                    return Err(AppError::Environment("当前平台不支持解压符号链接".into()));
                }
            }
            tar::EntryType::Link => {
                if rel_path.as_os_str().is_empty() {
                    return Err(AppError::Environment("压缩包顶层不能是硬链接".into()));
                }
                let link_name = entry
                    .link_name()
                    .map_err(AppError::Io)?
                    .ok_or_else(|| AppError::Environment("硬链接缺少目标".into()))?
                    .into_owned();
                let Some(link_rel) = strip_expected_prefix(&link_name, expected_prefix)? else {
                    return Err(AppError::Environment(format!(
                        "压缩包包含越界硬链接: {}",
                        link_name.display()
                    )));
                };
                if link_rel.as_os_str().is_empty() {
                    return Err(AppError::Environment("硬链接目标不能为空".into()));
                }
                let source_path = destination.join(link_rel);
                if let Some(parent) = target_path.parent() {
                    std::fs::create_dir_all(parent).map_err(AppError::Io)?;
                }
                if target_path.symlink_metadata().is_ok() {
                    let _ = std::fs::remove_file(&target_path);
                }
                if std::fs::hard_link(&source_path, &target_path).is_err() {
                    std::fs::copy(&source_path, &target_path).map_err(AppError::Io)?;
                }
            }
            tar::EntryType::XGlobalHeader | tar::EntryType::XHeader => {
                // Skip POSIX extended headers.
            }
            other => {
                return Err(AppError::Environment(format!(
                    "压缩包包含不受支持的条目类型: {other:?}"
                )));
            }
        }
    }

    Ok(())
}

fn strip_expected_prefix(path: &Path, expected_prefix: &str) -> Result<Option<PathBuf>> {
    let mut components = path.components().peekable();
    while matches!(components.peek(), Some(Component::CurDir)) {
        components.next();
    }
    let Some(first) = components.next() else {
        return Ok(None);
    };
    match first {
        Component::Normal(name) if name == expected_prefix => {}
        _ => return Ok(None),
    }

    let mut clean = PathBuf::new();
    for component in components {
        match component {
            Component::Normal(segment) => clean.push(segment),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(AppError::Environment(format!(
                    "压缩包包含不安全路径: {}",
                    path.display()
                )));
            }
        }
    }
    Ok(Some(clean))
}

fn is_relative_link_contained(parent_rel: &Path, link_target: &Path) -> bool {
    if link_target.is_absolute() {
        return false;
    }
    let mut depth: isize = 0;
    for component in parent_rel.components() {
        match component {
            Component::Normal(_) => depth += 1,
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => return false,
        }
    }
    for component in link_target.components() {
        match component {
            Component::Normal(_) => depth += 1,
            Component::CurDir => {}
            Component::ParentDir => {
                depth -= 1;
                if depth < 0 {
                    return false;
                }
            }
            Component::RootDir | Component::Prefix(_) => return false,
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_test_archive(
        path: &Path,
        build: impl FnOnce(&mut tar::Builder<flate2::write::GzEncoder<std::fs::File>>),
    ) -> String {
        let encoder = flate2::write::GzEncoder::new(
            std::fs::File::create(path).unwrap(),
            flate2::Compression::fast(),
        );
        let mut tar = tar::Builder::new(encoder);
        build(&mut tar);
        tar.into_inner().unwrap().finish().unwrap();
        hex::encode(Sha256::digest(std::fs::read(path).unwrap()))
    }

    #[test]
    fn checksum_requires_exact_filename_and_valid_digest() {
        let hash = "ab".repeat(32);
        assert_eq!(
            checksum_for(&format!("{hash}  runtime.tar.gz\n"), "runtime.tar.gz").unwrap(),
            hash
        );
        assert_eq!(
            checksum_for(
                &format!("{} *runtime.tar.gz\n", hash.to_uppercase()),
                "runtime.tar.gz"
            )
            .unwrap(),
            hash
        );
        assert!(checksum_for(&format!("{hash}  other.tar.gz"), "runtime.tar.gz").is_err());
        assert!(checksum_for("bad  runtime.tar.gz", "runtime.tar.gz").is_err());
    }

    #[test]
    fn extracts_regular_files_dirs_and_internal_relative_symlinks() {
        let dir = tempfile::tempdir().unwrap();
        let archive = dir.path().join("pkg.tar.gz");
        let dest = dir.path().join("out");
        let hash = write_test_archive(&archive, |tar| {
            let mut dir_header = tar::Header::new_gnu();
            dir_header.set_entry_type(tar::EntryType::Directory);
            dir_header.set_mode(0o755);
            dir_header.set_size(0);
            dir_header.set_cksum();
            tar.append_data(&mut dir_header, "pkg-root/bin", std::io::empty())
                .unwrap();

            let mut file_header = tar::Header::new_gnu();
            file_header.set_mode(0o755);
            file_header.set_size(4);
            file_header.set_cksum();
            tar.append_data(&mut file_header, "pkg-root/lib/cli.js", &b"test"[..])
                .unwrap();

            let mut sym_header = tar::Header::new_gnu();
            sym_header.set_entry_type(tar::EntryType::Symlink);
            sym_header.set_mode(0o777);
            sym_header.set_size(0);
            sym_header.set_cksum();
            tar.append_link(&mut sym_header, "pkg-root/bin/cli", "../lib/cli.js")
                .unwrap();
        });

        extract_verified_targz(&archive, &dest, "pkg-root", &hash, 1024 * 1024).unwrap();
        assert_eq!(std::fs::read(dest.join("lib/cli.js")).unwrap(), b"test");
        assert_eq!(std::fs::read(dest.join("bin/cli")).unwrap(), b"test");
    }

    #[test]
    fn rejects_checksum_mismatch_and_wrong_prefix() {
        let dir = tempfile::tempdir().unwrap();
        let archive = dir.path().join("pkg.tar.gz");
        let dest = dir.path().join("out");
        let hash = write_test_archive(&archive, |tar| {
            let mut header = tar::Header::new_gnu();
            header.set_mode(0o644);
            header.set_size(2);
            header.set_cksum();
            tar.append_data(&mut header, "pkg-root/file.txt", &b"ok"[..])
                .unwrap();
        });

        assert!(
            extract_verified_targz(&archive, &dest, "pkg-root", &"00".repeat(32), 1024).is_err()
        );
        assert!(!dest.exists());
        assert!(extract_verified_targz(&archive, &dest, "other-root", &hash, 1024).is_err());
    }

    #[test]
    fn rejects_escaping_and_absolute_symlinks() {
        let dir = tempfile::tempdir().unwrap();

        let escape_archive = dir.path().join("escape.tar.gz");
        let escape_dest = dir.path().join("escape-out");
        let escape_hash = write_test_archive(&escape_archive, |tar| {
            let mut header = tar::Header::new_gnu();
            header.set_entry_type(tar::EntryType::Symlink);
            header.set_mode(0o777);
            header.set_size(0);
            header.set_cksum();
            tar.append_link(&mut header, "pkg-root/bin/evil", "../../etc/passwd")
                .unwrap();
        });
        assert!(
            extract_verified_targz(
                &escape_archive,
                &escape_dest,
                "pkg-root",
                &escape_hash,
                1024
            )
            .is_err()
        );
        assert!(!escape_dest.join("bin/evil").exists());

        let abs_archive = dir.path().join("abs.tar.gz");
        let abs_dest = dir.path().join("abs-out");
        let abs_hash = write_test_archive(&abs_archive, |tar| {
            let mut header = tar::Header::new_gnu();
            header.set_entry_type(tar::EntryType::Symlink);
            header.set_mode(0o777);
            header.set_size(0);
            header.set_cksum();
            tar.append_link(&mut header, "pkg-root/bin/evil", "/bin/sh")
                .unwrap();
        });
        assert!(
            extract_verified_targz(&abs_archive, &abs_dest, "pkg-root", &abs_hash, 1024).is_err()
        );
        assert!(!abs_dest.join("bin/evil").exists());
    }
}

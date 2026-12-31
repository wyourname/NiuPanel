use crate::script::interpreter::archive;
use niupanel_common::download::{DownloadOptions, download_with_resume};
use niupanel_common::error::{AppError, Result};
use std::path::Path;
use std::time::Duration;
use tokio::sync::Mutex;

pub(super) static INSTALL_LOCK: Mutex<()> = Mutex::const_new(());
const MAX_ARCHIVE_SIZE: u64 = 150 * 1024 * 1024;
const MAX_EXTRACTED_SIZE: u64 = 600 * 1024 * 1024;

pub(super) async fn install(root: &Path, version: &str, mirror: &str) -> Result<()> {
    if std::env::consts::OS != "linux" || !archive::has_glibc() {
        return Err(AppError::Environment(
            "Node 官方预构建包需要 Linux glibc；请使用 Debian/Ubuntu 容器或系统提供的兼容 Node 环境，不会回退到源码编译".into(),
        ));
    }
    let platform = super::node_release_file_for_arch(std::env::consts::ARCH)
        .ok_or_else(|| AppError::Environment("当前架构没有受支持的 Node 预构建包".into()))?;
    let name = format!("node-v{version}-{platform}");
    let filename = format!("{name}.tar.gz");
    let staging = tempfile::tempdir_in(root).map_err(AppError::Io)?;
    let archive_path = staging.path().join(&filename);
    let sums = staging.path().join("SHASUMS256.txt");
    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(15))
        .build()
        .map_err(|error| AppError::Generic(error.to_string()))?;
    for (file, destination, max_size) in [
        ("SHASUMS256.txt", &sums, 1024 * 1024),
        (filename.as_str(), &archive_path, MAX_ARCHIVE_SIZE),
    ] {
        download_with_resume(
            &client,
            &format!("{mirror}/v{version}/{file}"),
            destination,
            None,
            DownloadOptions {
                timeout: Some(Duration::from_secs(300)),
                retries: 3,
                max_size: Some(max_size),
                ..DownloadOptions::default()
            },
            || false,
            |_| async {},
        )
        .await?;
    }
    let checksums = tokio::fs::read_to_string(&sums)
        .await
        .map_err(AppError::Io)?;
    let expected = archive::checksum_for(&checksums, &filename)?;
    let staged_runtime = staging.path().join("runtime");
    let extract_dest = staged_runtime.clone();
    let extract_archive = archive_path.clone();
    let extract_name = name.clone();
    tokio::task::spawn_blocking(move || {
        archive::extract_verified_targz(
            &extract_archive,
            &extract_dest,
            &extract_name,
            &expected,
            MAX_EXTRACTED_SIZE,
        )
    })
    .await
    .map_err(|error| AppError::Generic(error.to_string()))??;

    let node = staged_runtime.join("bin/node");
    if !super::node_matches_version(&node, version).await {
        return Err(AppError::Environment(format!(
            "预构建 Node {version} 无法运行或版本不符，请检查系统 glibc/libstdc++ 兼容性"
        )));
    }
    let npm_cli = staged_runtime.join("lib/node_modules/npm/bin/npm-cli.js");
    if !npm_cli.is_file() {
        return Err(AppError::Environment(format!(
            "Node {version} 发行包缺少内置 npm CLI"
        )));
    }

    // Atomically swap runtime/ while leaving package.json and node_modules untouched.
    let target_runtime = root.join("runtime");
    let previous_runtime = staging.path().join("previous-runtime");
    let had_previous = target_runtime.exists();
    if had_previous {
        tokio::fs::rename(&target_runtime, &previous_runtime)
            .await
            .map_err(AppError::Io)?;
    }
    if let Err(error) = tokio::fs::rename(&staged_runtime, &target_runtime).await {
        if had_previous {
            let _ = tokio::fs::rename(&previous_runtime, &target_runtime).await;
        }
        return Err(AppError::Io(error));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};

    #[test]
    fn checksum_requires_exact_filename_and_valid_digest() {
        let hash = "ab".repeat(32);
        assert_eq!(
            archive::checksum_for(&format!("{hash}  node.tar.gz\n"), "node.tar.gz").unwrap(),
            hash
        );
        assert!(archive::checksum_for(&format!("{hash}  other.tar.gz"), "node.tar.gz").is_err());
        assert!(archive::checksum_for("bad  node.tar.gz", "node.tar.gz").is_err());
    }

    #[test]
    fn extracts_full_node_runtime_tree_with_bundled_npm() {
        let dir = tempfile::tempdir().unwrap();
        let archive_path = dir.path().join("node.tar.gz");
        let output = dir.path().join("runtime");
        let encoder = flate2::write::GzEncoder::new(
            std::fs::File::create(&archive_path).unwrap(),
            flate2::Compression::fast(),
        );
        let mut tar = tar::Builder::new(encoder);

        let mut node_header = tar::Header::new_gnu();
        node_header.set_size(4);
        node_header.set_mode(0o755);
        node_header.set_cksum();
        tar.append_data(&mut node_header, "node-test/bin/node", &b"node"[..])
            .unwrap();

        let mut npm_header = tar::Header::new_gnu();
        npm_header.set_size(3);
        npm_header.set_mode(0o644);
        npm_header.set_cksum();
        tar.append_data(
            &mut npm_header,
            "node-test/lib/node_modules/npm/bin/npm-cli.js",
            &b"npm"[..],
        )
        .unwrap();

        let mut sym_header = tar::Header::new_gnu();
        sym_header.set_entry_type(tar::EntryType::Symlink);
        sym_header.set_size(0);
        sym_header.set_mode(0o777);
        sym_header.set_cksum();
        tar.append_link(
            &mut sym_header,
            "node-test/bin/npm",
            "../lib/node_modules/npm/bin/npm-cli.js",
        )
        .unwrap();

        tar.into_inner().unwrap().finish().unwrap();
        let hash = hex::encode(Sha256::digest(std::fs::read(&archive_path).unwrap()));

        assert!(
            archive::extract_verified_targz(
                &archive_path,
                &output,
                "node-test",
                &"00".repeat(32),
                MAX_EXTRACTED_SIZE,
            )
            .is_err()
        );
        assert!(!output.exists());

        archive::extract_verified_targz(
            &archive_path,
            &output,
            "node-test",
            &hash,
            MAX_EXTRACTED_SIZE,
        )
        .unwrap();
        assert_eq!(std::fs::read(output.join("bin/node")).unwrap(), b"node");
        assert_eq!(
            std::fs::read(output.join("lib/node_modules/npm/bin/npm-cli.js")).unwrap(),
            b"npm"
        );
        assert_eq!(std::fs::read(output.join("bin/npm")).unwrap(), b"npm");
    }

    #[test]
    fn rejects_archive_symlinks_escaping_runtime_root() {
        let dir = tempfile::tempdir().unwrap();
        let archive_path = dir.path().join("node.tar.gz");
        let output = dir.path().join("runtime");
        let encoder = flate2::write::GzEncoder::new(
            std::fs::File::create(&archive_path).unwrap(),
            flate2::Compression::fast(),
        );
        let mut tar = tar::Builder::new(encoder);
        let mut header = tar::Header::new_gnu();
        header.set_entry_type(tar::EntryType::Symlink);
        header.set_size(0);
        header.set_mode(0o755);
        header.set_cksum();
        tar.append_link(&mut header, "node-test/bin/node", "/bin/sh")
            .unwrap();
        tar.into_inner().unwrap().finish().unwrap();
        let hash = hex::encode(Sha256::digest(std::fs::read(&archive_path).unwrap()));
        assert!(
            archive::extract_verified_targz(
                &archive_path,
                &output,
                "node-test",
                &hash,
                MAX_EXTRACTED_SIZE,
            )
            .is_err()
        );
        assert!(!output.join("bin/node").exists());
    }

    #[tokio::test]
    #[ignore = "downloads a real Node distribution; run explicitly for installation smoke tests"]
    async fn installs_official_binary_with_bundled_npm() {
        let dir = tempfile::tempdir().unwrap();
        install(dir.path(), "22.14.0", "https://nodejs.org/dist")
            .await
            .unwrap();
        assert!(
            super::super::node_matches_version(&dir.path().join("runtime/bin/node"), "22.14.0")
                .await
        );
        assert!(
            dir.path()
                .join("runtime/lib/node_modules/npm/bin/npm-cli.js")
                .is_file()
        );
        assert!(!dir.path().join("node_modules").exists());
        let entries = std::fs::read_dir(dir.path()).unwrap().count();
        assert_eq!(entries, 1, "temporary downloads must be cleaned up");
    }
}

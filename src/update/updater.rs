use super::REPO_SLUG;
use super::checker::clean_old_binaries;
use crate::cli::UpdateArgs;
use crate::ui::ColorTheme;
use anyhow::{Result, anyhow};
use std::path::{Path, PathBuf};
use unbound_updater_core::{
    ArchiveExtractor, GitHubReleaseSource, InstallLayout, PlatformTarget, ReleaseSource, SemVer,
    SystemArchiveExtractor, UpdateConfig, UpdateError, UpdateReport, UpdateResult, UpdaterEngine,
    VersionPolicy,
};

fn build_version_policy(args: &UpdateArgs) -> VersionPolicy {
    let mut policy = match args.tag.as_deref().and_then(|raw| SemVer::parse(raw).ok()) {
        Some(ver) if ver.is_prerelease() => VersionPolicy::prerelease(),
        _ => VersionPolicy::stable(),
    };
    if !args.check {
        policy = policy.with_force(args.force);
    }
    policy
}

fn build_update_config(
    args: &UpdateArgs,
    current_version: &str,
    target: PlatformTarget,
    install_dir: PathBuf,
) -> UpdateConfig {
    let binary_name = target.binary_name("bque");
    let layout = InstallLayout::SingleBinary {
        install_dir,
        binary_name,
        bundle_subdir: Some(String::from("bque")),
        raw_binary_asset: false,
    };

    let mut config = UpdateConfig::new(
        REPO_SLUG,
        current_version,
        target.asset_name("bque"),
        layout,
    );
    config.target_version = args.tag.clone();
    config.policy = build_version_policy(args);
    config.dry_run = args.check;
    config.verify_checksum = true;
    config.cleanup_old_files = !args.check;
    config
}

pub(crate) fn run_update_with_engine<S: ReleaseSource, E: ArchiveExtractor>(
    engine: &UpdaterEngine<S, E>,
    args: &UpdateArgs,
    current_version: &str,
    target: PlatformTarget,
    install_dir: &Path,
) -> UpdateResult<UpdateReport> {
    let config = build_update_config(args, current_version, target, install_dir.to_path_buf());
    engine.update(&config)
}

fn install_dir_for_current_exe(current_exe: &Path) -> PathBuf {
    current_exe
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn handle_update(args: UpdateArgs) -> Result<()> {
    let theme = ColorTheme::new();
    let current_version = env!("CARGO_PKG_VERSION");

    clean_old_binaries();

    println!("{} Checking for updates...", theme.badge_bque());

    let current_exe = std::env::current_exe()?;
    let install_dir = install_dir_for_current_exe(&current_exe);
    let source = GitHubReleaseSource::default().with_user_agent(format!("bque/{current_version}"));
    let engine = UpdaterEngine::new(source, SystemArchiveExtractor);

    if args.check {
        let target = PlatformTarget::current().unwrap_or(PlatformTarget {
            os: "linux",
            arch: "x86_64",
            archive_ext: "tar.gz",
            binary_ext: "",
        });
        let report =
            run_update_with_engine(&engine, &args, current_version, target, &install_dir)
                .map_err(|err| {
                    anyhow!(
                        "Failed to check latest release from GitHub ({err}). Check your network connection or visit https://github.com/pengjiaxusz/bque/releases"
                    )
                })?;

        if !report.skipped_up_to_date {
            println!(
                "{} 🔔 A new version is available: {} ➜ {}",
                theme.badge_bque(),
                theme.dim(&format!("v{current_version}")),
                theme.bold_green(&report.target_tag)
            );
            println!("  Run '{}' to upgrade.", theme.bold_cyan("bque update"));
        } else {
            println!(
                "{} ✔ bque is up to date (v{}).",
                theme.badge_bque(),
                current_version
            );
        }
        return Ok(());
    }

    let update_result = match PlatformTarget::current() {
        Ok(target) => {
            if let Some(tag) = &args.tag {
                println!(
                    "{} 🚀 Updating bque from v{} ➜ {}...",
                    theme.badge_bque(),
                    current_version,
                    theme.bold_green(tag)
                );
            }
            run_update_with_engine(&engine, &args, current_version, target, &install_dir)
        }
        Err(err) => Err(err),
    };

    match update_result {
        Ok(report) if report.skipped_up_to_date => {
            println!(
                "{} ✔ bque is already on the latest version (v{}). Use '--force' to reinstall.",
                theme.badge_bque(),
                current_version
            );
            Ok(())
        }
        Ok(report) => {
            let installed_path = report
                .replaced_paths
                .first()
                .map(PathBuf::as_path)
                .unwrap_or(current_exe.as_path());
            println!(
                "{} ✨ Successfully updated bque to {}!",
                theme.badge_bque(),
                theme.bold_green(&report.target_tag)
            );
            if let Some(digest) = &report.sha256 {
                println!("  SHA-256 verified: {}", theme.dim(digest));
            }
            println!(
                "  Installed at: {}",
                theme.dim(&installed_path.display().to_string())
            );
            Ok(())
        }
        Err(
            err @ (UpdateError::ChecksumMismatch { .. }
            | UpdateError::MissingChecksum(_)
            | UpdateError::InvalidVersion(_)
            | UpdateError::InstallFailed { .. }),
        ) => Err(anyhow!("Failed to update bque: {err}")),
        Err(err) => {
            // Fallback: if prebuilt release download is unavailable, try cargo install
            println!(
                "{} Direct release update unavailable ({}), falling back to cargo install...",
                theme.badge_bque(),
                theme.dim(&err.to_string())
            );

            let cargo_status = std::process::Command::new("cargo")
                .args([
                    "install",
                    "--git",
                    "https://github.com/pengjiaxusz/bque.git",
                    "--force",
                ])
                .status();

            if let Ok(s) = cargo_status
                && s.success()
            {
                println!(
                    "{} ✨ Successfully installed latest bque via cargo!",
                    theme.badge_bque()
                );
                return Ok(());
            }

            let manual_cmd = if cfg!(windows) {
                "irm https://github.com/pengjiaxusz/bque/releases/latest/download/install.ps1 | iex"
            } else {
                "curl -fsSL https://github.com/pengjiaxusz/bque/releases/latest/download/install.sh | sh"
            };

            Err(anyhow!(
                "Failed to update bque ({err}). You can update manually using:\n  {manual_cmd}"
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};
    use unbound_updater_core::{
        CHECKSUM_MANIFEST_NAME, ChecksumVerifier, MemoryArchiveExtractor, MemoryReleaseSource,
        ReleaseMetadata,
    };

    static TEST_SEQ: AtomicU64 = AtomicU64::new(0);

    fn temp_install_dir(label: &str) -> PathBuf {
        let seq = TEST_SEQ.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "bque-updater-test-{label}-{}-{seq}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create temp install dir");
        dir
    }

    fn linux_target() -> PlatformTarget {
        PlatformTarget {
            os: "linux",
            arch: "x86_64",
            archive_ext: "tar.gz",
            binary_ext: "",
        }
    }

    fn seed_release(
        tag: &str,
        prerelease: bool,
        archive_bytes: &[u8],
        sums_override: Option<String>,
    ) -> (
        ReleaseMetadata,
        MemoryReleaseSource,
        MemoryArchiveExtractor,
        String,
    ) {
        let target = linux_target();
        let asset_name = target.asset_name("bque");
        let release = ReleaseMetadata::github(REPO_SLUG, tag, prerelease).expect("valid release");
        let digest = ChecksumVerifier::compute_hex(archive_bytes);
        let manifest = sums_override.unwrap_or_else(|| format!("{digest}  {asset_name}\n"));

        let source = MemoryReleaseSource::new()
            .with_release(release.clone())
            .with_asset(release.asset_url(&asset_name), archive_bytes.to_vec())
            .with_asset(
                release.asset_url(CHECKSUM_MANIFEST_NAME),
                manifest.into_bytes(),
            );
        let extractor = MemoryArchiveExtractor::new()
            .with_file("bque/bque", format!("new-bque-binary-{tag}").into_bytes());

        (release, source, extractor, digest)
    }

    #[test]
    fn check_mode_reports_available_update_without_modifying_disk() {
        let dir = temp_install_dir("check-avail");
        let exe = dir.join("bque");
        std::fs::write(&exe, b"old-binary").expect("seed existing binary");

        let (_, source, extractor, _) = seed_release("v0.4.0", false, b"archive-0.4.0", None);
        let engine = UpdaterEngine::new(source, extractor);
        let args = UpdateArgs {
            check: true,
            force: false,
            tag: None,
        };

        let report = run_update_with_engine(&engine, &args, "0.3.2", linux_target(), &dir)
            .expect("check succeeds");
        assert!(report.dry_run);
        assert!(!report.skipped_up_to_date);
        assert_eq!(report.target_tag, "v0.4.0");
        assert_eq!(std::fs::read(&exe).expect("read exe"), b"old-binary");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn check_mode_reports_up_to_date_when_versions_match() {
        let dir = temp_install_dir("check-uptodate");
        let (_, source, extractor, _) = seed_release("v0.3.2", false, b"archive-0.3.2", None);
        let engine = UpdaterEngine::new(source, extractor);
        let args = UpdateArgs {
            check: true,
            force: false,
            tag: None,
        };

        let report = run_update_with_engine(&engine, &args, "0.3.2", linux_target(), &dir)
            .expect("check succeeds");
        assert!(report.dry_run);
        assert!(report.skipped_up_to_date);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn update_verifies_sha256_swaps_binary_and_cleans_old_backups() {
        let dir = temp_install_dir("happy-swap");
        let exe = dir.join("bque");
        let leftover = dir.join("bque.old-999-0");
        std::fs::write(&exe, b"old-bque-0.3.2").expect("seed existing binary");
        std::fs::write(&leftover, b"stale-backup").expect("seed stale backup");

        let (_, source, extractor, expected_digest) =
            seed_release("v0.4.0", false, b"archive-bytes-0.4.0", None);
        let engine = UpdaterEngine::new(source, extractor);
        let args = UpdateArgs {
            check: false,
            force: false,
            tag: None,
        };

        let report = run_update_with_engine(&engine, &args, "0.3.2", linux_target(), &dir)
            .expect("update succeeds");
        assert!(!report.skipped_up_to_date);
        assert_eq!(report.target_tag, "v0.4.0");
        assert_eq!(report.sha256.as_deref(), Some(expected_digest.as_str()));
        assert_eq!(report.cleaned_backups, 1);
        assert_eq!(report.replaced_paths, vec![exe.clone()]);
        assert_eq!(
            std::fs::read(&exe).expect("read replaced exe"),
            b"new-bque-binary-v0.4.0"
        );
        assert!(!leftover.exists());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn update_rejects_checksum_mismatch_and_preserves_existing_binary() {
        let dir = temp_install_dir("bad-checksum");
        let exe = dir.join("bque");
        std::fs::write(&exe, b"original-bque").expect("seed existing binary");

        let bad_manifest = format!("{}  bque-linux-x86_64.tar.gz\n", "0".repeat(64));
        let (_, source, extractor, _) =
            seed_release("v0.4.0", false, b"tampered-archive", Some(bad_manifest));
        let engine = UpdaterEngine::new(source, extractor);
        let args = UpdateArgs {
            check: false,
            force: false,
            tag: None,
        };

        let err = run_update_with_engine(&engine, &args, "0.3.2", linux_target(), &dir)
            .expect_err("must reject mismatched sha256");
        assert!(matches!(err, UpdateError::ChecksumMismatch { .. }));
        assert_eq!(std::fs::read(&exe).expect("read exe"), b"original-bque");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn update_rejects_missing_checksum_entry_and_preserves_existing_binary() {
        let dir = temp_install_dir("missing-checksum");
        let exe = dir.join("bque");
        std::fs::write(&exe, b"original-bque").expect("seed existing binary");

        let other_manifest = format!("{}  bque-windows-x86_64.zip\n", "a".repeat(64));
        let (_, source, extractor, _) =
            seed_release("v0.4.0", false, b"archive-bytes", Some(other_manifest));
        let engine = UpdaterEngine::new(source, extractor);
        let args = UpdateArgs {
            check: false,
            force: false,
            tag: None,
        };

        let err = run_update_with_engine(&engine, &args, "0.3.2", linux_target(), &dir)
            .expect_err("must reject missing checksum entry");
        assert!(matches!(err, UpdateError::MissingChecksum(_)));
        assert_eq!(std::fs::read(&exe).expect("read exe"), b"original-bque");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn force_flag_reinstalls_same_version_or_explicit_downgrade_tag() {
        let dir = temp_install_dir("force-tag");
        let exe = dir.join("bque");
        std::fs::write(&exe, b"old-bque-0.3.2").expect("seed existing binary");

        let (_, source, extractor, _) = seed_release("v0.3.1", false, b"archive-0.3.1", None);
        let engine = UpdaterEngine::new(source, extractor);

        let skip_args = UpdateArgs {
            check: false,
            force: false,
            tag: Some(String::from("v0.3.1")),
        };
        let skipped = run_update_with_engine(&engine, &skip_args, "0.3.2", linux_target(), &dir)
            .expect("non-force downgrade skips");
        assert!(skipped.skipped_up_to_date);
        assert_eq!(std::fs::read(&exe).expect("read exe"), b"old-bque-0.3.2");

        let force_args = UpdateArgs {
            check: false,
            force: true,
            tag: Some(String::from("v0.3.1")),
        };
        let forced = run_update_with_engine(&engine, &force_args, "0.3.2", linux_target(), &dir)
            .expect("force downgrade succeeds");
        assert!(!forced.skipped_up_to_date);
        assert_eq!(forced.target_tag, "v0.3.1");
        assert_eq!(
            std::fs::read(&exe).expect("read replaced exe"),
            b"new-bque-binary-v0.3.1"
        );

        let _ = std::fs::remove_dir_all(&dir);
    }
}

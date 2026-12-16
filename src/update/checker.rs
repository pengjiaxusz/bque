use super::REPO_SLUG;
use crate::ui::ColorTheme;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use unbound_updater_core::{
    ArchiveExtractor, GitHubReleaseSource, ReleaseSource, SemVer, SystemArchiveExtractor,
    UpdaterEngine, VersionPolicy, cleanup_old_backups,
};

const DEFAULT_CHECK_INTERVAL_HOURS: i64 = 24;
const DEFAULT_NOTIFY_INTERVAL_HOURS: i64 = 24;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UpdateCache {
    pub last_checked: DateTime<Utc>,
    pub latest_version: String,
    pub last_notified: Option<DateTime<Utc>>,
}

pub fn get_cache_path() -> PathBuf {
    #[cfg(windows)]
    if let Some(local_app_data) = std::env::var_os("LOCALAPPDATA") {
        let dir = PathBuf::from(local_app_data).join("bque");
        let _ = std::fs::create_dir_all(&dir);
        return dir.join("update_cache.json");
    }

    #[cfg(unix)]
    {
        if let Some(xdg_cache) = std::env::var_os("XDG_CACHE_HOME")
            && !xdg_cache.is_empty()
        {
            let dir = PathBuf::from(xdg_cache).join("bque");
            let _ = std::fs::create_dir_all(&dir);
            return dir.join("update_cache.json");
        }
        if let Some(home) = std::env::var_os("HOME")
            && !home.is_empty()
        {
            let dir = PathBuf::from(home).join(".cache").join("bque");
            let _ = std::fs::create_dir_all(&dir);
            return dir.join("update_cache.json");
        }
    }

    let dir = std::env::temp_dir().join("bque");
    let _ = std::fs::create_dir_all(&dir);
    dir.join("update_cache.json")
}

pub fn load_cache() -> Option<UpdateCache> {
    let path = get_cache_path();
    let data = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&data).ok()
}

pub fn save_cache(cache: &UpdateCache) {
    let path = get_cache_path();
    if let Ok(data) = serde_json::to_string_pretty(cache) {
        let _ = std::fs::write(path, data);
    }
}

/// Returns true when `remote` is a strictly newer semantic version than `current`.
pub fn is_newer_version(current: &str, remote: &str) -> bool {
    match (SemVer::parse(current), SemVer::parse(remote)) {
        (Ok(curr), Ok(rem)) => VersionPolicy::stable().should_update(&curr, &rem),
        _ => false,
    }
}

pub(crate) fn fetch_latest_version_with_engine<S: ReleaseSource, E: ArchiveExtractor>(
    engine: &UpdaterEngine<S, E>,
    current_version: &str,
) -> Option<String> {
    engine
        .check(REPO_SLUG, current_version, &VersionPolicy::stable())
        .ok()
        .map(|report| report.latest_tag)
}

pub fn fetch_remote_latest_version() -> Option<String> {
    let source = GitHubReleaseSource::default()
        .with_user_agent(format!("bque/{}", env!("CARGO_PKG_VERSION")));
    let engine = UpdaterEngine::new(source, SystemArchiveExtractor);
    fetch_latest_version_with_engine(&engine, env!("CARGO_PKG_VERSION"))
}

/// Spawns a background thread to check for updates if the interval has passed.
/// Never blocks the main command.
pub fn maybe_spawn_background_check() {
    let now = Utc::now();
    let cache = load_cache();

    let check_interval_hours = std::env::var("BQUE_UPDATE_CHECK_INTERVAL_HOURS")
        .ok()
        .and_then(|s| s.parse::<i64>().ok())
        .unwrap_or(DEFAULT_CHECK_INTERVAL_HOURS);

    let needs_check = match &cache {
        Some(c) => (now - c.last_checked).num_hours() >= check_interval_hours,
        None => true,
    };

    if needs_check {
        std::thread::spawn(move || {
            if let Some(remote_ver) = fetch_remote_latest_version() {
                let mut current_cache = load_cache().unwrap_or(UpdateCache {
                    last_checked: now,
                    latest_version: remote_ver.clone(),
                    last_notified: None,
                });
                current_cache.last_checked = Utc::now();
                current_cache.latest_version = remote_ver;
                save_cache(&current_cache);
            }
        });
    }
}

/// Checks if an update notification should be displayed, and prints a styled notice if so.
pub fn check_and_print_notice(theme: &ColorTheme) {
    let current_version = env!("CARGO_PKG_VERSION");
    let mut cache = match load_cache() {
        Some(c) => c,
        None => return,
    };

    if !is_newer_version(current_version, &cache.latest_version) {
        return;
    }

    let now = Utc::now();
    let notify_interval_hours = std::env::var("BQUE_UPDATE_NOTIFY_INTERVAL_HOURS")
        .ok()
        .and_then(|s| s.parse::<i64>().ok())
        .unwrap_or(DEFAULT_NOTIFY_INTERVAL_HOURS);

    let should_notify = match cache.last_notified {
        Some(last) => (now - last).num_hours() >= notify_interval_hours,
        None => true,
    };

    if should_notify {
        let remote_tag = &cache.latest_version;
        println!();
        println!(
            "{}{}",
            theme.dim("╭─ "),
            theme.bold_yellow("bque update available ──────────────────────────────")
        );
        println!(
            "{} 🔔 A new version of bque is available: {} ➜ {}",
            theme.dim("│"),
            theme.dim(&format!("v{}", current_version)),
            theme.bold_green(remote_tag)
        );
        println!(
            "{}    Run '{}' to upgrade.",
            theme.dim("│"),
            theme.bold_cyan("bque update")
        );
        println!(
            "{}",
            theme.dim("╰──────────────────────────────────────────────────────────")
        );

        cache.last_notified = Some(now);
        save_cache(&cache);
    }
}

pub(crate) fn clean_old_binaries_for_exe(exe_path: &Path) -> usize {
    match (
        exe_path.parent(),
        exe_path.file_name().and_then(|n| n.to_str()),
    ) {
        (Some(dir), Some(name)) => cleanup_old_backups(dir, name),
        _ => 0,
    }
}

/// Automatically removes leftover `.old` / `.old-*` executables from previous updates.
pub fn clean_old_binaries() {
    if let Ok(current_exe) = std::env::current_exe() {
        let _ = clean_old_binaries_for_exe(&current_exe);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use unbound_updater_core::{MemoryArchiveExtractor, MemoryReleaseSource, ReleaseMetadata};

    #[test]
    fn test_is_newer_version() {
        assert!(is_newer_version("0.1.0", "v0.1.1"));
        assert!(is_newer_version("0.1.0", "0.2.0"));
        assert!(is_newer_version("0.1.0", "1.0.0"));
        assert!(is_newer_version("0.3.2-rc.1", "v0.3.2"));
        assert!(!is_newer_version("0.1.1", "v0.1.0"));
        assert!(!is_newer_version("0.1.0", "v0.1.0"));
        assert!(!is_newer_version("0.3.2", "v0.3.2-beta.1"));
        assert!(!is_newer_version("not-a-semver", "v0.1.0"));
        assert!(!is_newer_version("0.1.0", "not-a-semver"));
    }

    #[test]
    fn test_fetch_latest_version_selects_highest_stable_release() {
        let source = MemoryReleaseSource::new()
            .with_release(ReleaseMetadata::github(REPO_SLUG, "v0.3.2", false).expect("valid"))
            .with_release(ReleaseMetadata::github(REPO_SLUG, "v0.4.0", false).expect("valid"))
            .with_release(ReleaseMetadata::github(REPO_SLUG, "v0.5.0-rc.1", true).expect("valid"));
        let engine = UpdaterEngine::new(source, MemoryArchiveExtractor::new());

        let latest = fetch_latest_version_with_engine(&engine, "0.3.2");
        assert_eq!(latest.as_deref(), Some("v0.4.0"));
    }

    #[test]
    fn test_clean_old_binaries_removes_legacy_and_versioned_backups() {
        let dir = std::env::temp_dir().join(format!("bque-clean-old-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create temp dir");

        let exe = dir.join("bque");
        let legacy_old = dir.join("bque.old");
        let pid_old = dir.join("bque.old-1234-0");
        let incoming = dir.join(".bque.incoming-1234-0");
        let unrelated = dir.join("keep.txt");

        std::fs::write(&exe, b"active").expect("write active");
        std::fs::write(&legacy_old, b"old1").expect("write legacy old");
        std::fs::write(&pid_old, b"old2").expect("write pid old");
        std::fs::write(&incoming, b"tmp").expect("write incoming");
        std::fs::write(&unrelated, b"keep").expect("write unrelated");

        let removed = clean_old_binaries_for_exe(&exe);
        assert_eq!(removed, 3);
        assert!(exe.exists());
        assert!(!legacy_old.exists());
        assert!(!pid_old.exists());
        assert!(!incoming.exists());
        assert!(unrelated.exists());

        let _ = std::fs::remove_dir_all(&dir);
    }
}

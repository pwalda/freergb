// SPDX-License-Identifier: GPL-2.0-or-later
//! What the Store package's OpenRGB service decides, apart from Windows itself (main.rs).

use std::path::{Path, PathBuf};
use std::time::Duration;

/// The service's name in the package manifest. Not the installer's `freeRGB-OpenRGB`, so the
/// two can be on one PC.
pub const SERVICE: &str = "freeRGB-OpenRGB-Store";
pub const PORT: u16 = 6742;

/// A run this long was healthy: the next crash starts counting from one again.
const HEALTHY: Duration = Duration::from_secs(60);

/// Where OpenRGB keeps its settings: the SYSTEM account's own profile, which other users
/// cannot write to (in ProgramData any user could plant files for a SYSTEM process to read).
pub fn config_dir(appdata: Option<PathBuf>, windows: &Path) -> PathBuf {
    appdata
        .unwrap_or_else(|| windows.join(r"System32\config\systemprofile\AppData\Roaming"))
        .join("freeRGB")
        .join("OpenRGB")
}

/// `--noautoconnect` for the reason given at `ServerCommand::openrgb` in freergb-supervisor.
pub fn args(config: &Path) -> Vec<std::ffi::OsString> {
    vec![
        "--server".into(),
        "--noautoconnect".into(),
        "--server-port".into(),
        PORT.to_string().into(),
        "--config".into(),
        config.into(),
    ]
}

/// The pauses before starting a stopped OpenRGB again. A package manifest has no recovery
/// actions, so these are the ones the installer gives its service.
#[derive(Default)]
pub struct Restarts(u32);

impl Restarts {
    pub fn after(&mut self, ran: Duration) -> Duration {
        self.0 = if ran >= HEALTHY { 1 } else { self.0 + 1 };
        Duration::from_secs(if self.0 <= 2 { 5 } else { 60 })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_go_to_the_profile_even_without_appdata() {
        let own = config_dir(Some("profile".into()), Path::new("windows"));
        assert_eq!(own, Path::new("profile").join("freeRGB").join("OpenRGB"));
        let fallback = config_dir(None, Path::new("windows"));
        assert!(fallback.to_string_lossy().contains("systemprofile"));
        assert!(fallback.ends_with(Path::new("freeRGB").join("OpenRGB")));
    }

    #[test]
    fn openrgb_runs_headless_with_the_given_settings() {
        let a = args(Path::new("cfg"));
        assert_eq!(
            a,
            [
                "--server",
                "--noautoconnect",
                "--server-port",
                "6742",
                "--config",
                "cfg"
            ]
        );
    }

    #[test]
    fn a_crash_loop_slows_down_until_a_healthy_run() {
        let (short, long) = (Duration::from_secs(1), Duration::from_secs(3600));
        let mut r = Restarts::default();
        let secs: Vec<u64> = [short, short, short, short, long, short, short]
            .into_iter()
            .map(|ran| r.after(ran).as_secs())
            .collect();
        assert_eq!(secs, [5, 5, 60, 60, 5, 5, 60]);
    }
}

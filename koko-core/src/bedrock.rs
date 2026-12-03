//! Bedrock Edition support through the external mcpelauncher project
//! (https://github.com/minecraft-linux/mcpelauncher-manifest, GPLv3).
//!
//! Koko never ships, builds or downloads mcpelauncher's code, and it never
//! downloads the game: mcpelauncher itself signs into Google Play, which
//! requires owning Minecraft Bedrock there, and downloads the Android build.
//! Koko only finds an existing install and opens it, the same way Prism
//! launches an external tool.

use std::path::PathBuf;
use std::process::Command;

/// What the user needs to know before pressing play on a Bedrock instance.
pub const REQUIREMENTS: &str = "Bedrock Edition runs through the mcpelauncher project. \
It needs Minecraft: Bedrock bought on Google Play (sign-in and the game download \
happen inside mcpelauncher, with an Xbox Live account), a 64-bit x86 CPU with \
SSSE3/SSE4.1/SSE4.2/POPCNT, and OpenGL ES 3.0 for recent versions.";

/// The install hint shown when no mcpelauncher is found.
pub const INSTALL_HINT: &str =
    "flatpak install flathub io.mrarm.mcpelauncher  (or your distro's mcpelauncher-ui-qt package)";

/// A way to start mcpelauncher on this machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Backend {
    /// `mcpelauncher-ui-qt` on PATH (distro package or manual install).
    Native(PathBuf),
    /// The Flathub build.
    Flatpak,
}

impl Backend {
    /// The command that opens the mcpelauncher window.
    pub fn command(&self) -> Command {
        match self {
            Backend::Native(p) => Command::new(p),
            Backend::Flatpak => {
                let mut c = Command::new("flatpak");
                c.arg("run").arg("io.mrarm.mcpelauncher");
                c
            }
        }
    }

    pub fn label(&self) -> String {
        match self {
            Backend::Native(p) => format!("mcpelauncher-ui-qt ({})", p.display()),
            Backend::Flatpak => "flatpak io.mrarm.mcpelauncher".to_string(),
        }
    }
}

/// Find an executable `name` on PATH.
fn on_path(name: &str) -> Option<PathBuf> {
    let paths = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&paths) {
        let p = dir.join(name);
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

/// Find a usable mcpelauncher install, preferring a native one.
pub fn detect() -> Option<Backend> {
    if let Some(p) = on_path("mcpelauncher-ui-qt") {
        return Some(Backend::Native(p));
    }
    let flatpak = Command::new("flatpak")
        .args(["info", "io.mrarm.mcpelauncher"])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .ok()?;
    flatpak.success().then_some(Backend::Flatpak)
}

/// The CPU features mcpelauncher needs on x86_64 Linux, and which are present.
/// (missing, ok); `missing` is empty when everything needed is there.
/// Always `(vec![], true)` off Linux, where the check does not apply.
pub fn cpu_features() -> (Vec<&'static str>, bool) {
    let needed = ["ssse3", "sse4_1", "sse4_2", "popcnt"];
    let Ok(info) = std::fs::read_to_string("/proc/cpuinfo") else {
        return (Vec::new(), true);
    };
    let flags = info
        .lines()
        .find(|l| l.starts_with("flags"))
        .unwrap_or_default();
    let missing: Vec<&'static str> = needed
        .into_iter()
        .filter(|f| !flags.split_whitespace().any(|w| w == *f))
        .collect();
    let ok = missing.is_empty();
    (missing, ok)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flatpak_command_shape() {
        let c = Backend::Flatpak.command();
        let args: Vec<_> = c.get_args().collect();
        assert_eq!(c.get_program(), "flatpak");
        assert_eq!(args, ["run", "io.mrarm.mcpelauncher"]);
    }

    #[test]
    fn cpu_check_runs_on_this_machine() {
        let (missing, ok) = cpu_features();
        assert_eq!(missing.is_empty(), ok);
    }
}

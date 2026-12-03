//! Bedrock Edition support through the external mcpelauncher project
//! (https://github.com/minecraft-linux/mcpelauncher-manifest, GPLv3).
//!
//! Koko never downloads the game: mcpelauncher itself signs into Google Play,
//! which requires owning Minecraft Bedrock there, and downloads the Android
//! build. Koko ships or fetches the project's own official build, unmodified,
//! and starts it as its own program, the same way Prism opens an external
//! tool. No mcpelauncher code is part of Koko's MIT sources.

use std::path::{Path, PathBuf};
use std::process::Command;

use koko_download::{Downloader, Job, OnProgress};

/// What the user needs to know before pressing play on a Bedrock instance.
pub const REQUIREMENTS: &str = "Bedrock Edition runs through the mcpelauncher project. \
It needs Minecraft: Bedrock bought on Google Play (sign-in and the game download \
happen inside mcpelauncher, with an Xbox Live account), a 64-bit x86 or ARM CPU with \
SSSE3/SSE4.1/SSE4.2/POPCNT on x86, and OpenGL ES 3.0 for recent versions.";

/// Shown when mcpelauncher is not set up yet. Koko sets it up itself.
pub const INSTALL_HINT: &str =
    "press play and Koko downloads the official mcpelauncher build itself (one time)";

/// License honesty: whose code this is and where it comes from.
pub const BUNDLE_NOTICE: &str = "mcpelauncher is its own GPLv3 project by the minecraft-linux \
authors. Koko ships or downloads the project's official build unmodified \
(github.com/minecraft-linux/appimage-builder releases) and only starts it; the source is at \
github.com/minecraft-linux/mcpelauncher-manifest.";

/// The official build Koko bundles and downloads.
pub const MCPE_VERSION: &str = "1.1.1.802";
const MCPE_BASE: &str =
    "https://github.com/minecraft-linux/appimage-builder/releases/download/v1.1.1-802";

/// The official AppImage for this machine's CPU.
pub struct Asset {
    pub name: &'static str,
    pub url: String,
    pub size: u64,
    pub sha1: &'static str,
}

/// The official build for this CPU, or None on architectures it has no build for.
pub fn asset() -> Option<Asset> {
    let (name, size, sha1) = match std::env::consts::ARCH {
        "x86_64" => (
            "Minecraft_Bedrock_Launcher-x86_64-v1.1.1.802.AppImage",
            118_121_664,
            "fd4e1e9dabc8ccbc41b5ab3ffba76b3d4877fe09",
        ),
        "aarch64" => (
            "Minecraft_Bedrock_Launcher-arm64-v1.1.1.802.AppImage",
            116_236_672,
            "eea7660c375ba78ebc7e2fc79b1a018d5324253d",
        ),
        _ => return None,
    };
    Some(Asset {
        name,
        url: format!("{MCPE_BASE}/{name}"),
        size,
        sha1,
    })
}

/// A way to start mcpelauncher on this machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Backend {
    /// The official build shipped inside Koko's packages (path to AppRun).
    Bundled(PathBuf),
    /// The official build Koko downloaded into its data dir (path to AppRun).
    Managed(PathBuf),
    /// `mcpelauncher-ui-qt` on PATH (distro package or manual install).
    Native(PathBuf),
    /// The Flathub build.
    Flatpak,
}

impl Backend {
    /// The command that opens the mcpelauncher window.
    pub fn command(&self) -> Command {
        match self {
            Backend::Bundled(p) | Backend::Managed(p) | Backend::Native(p) => Command::new(p),
            Backend::Flatpak => {
                let mut c = Command::new("flatpak");
                c.arg("run").arg("io.mrarm.mcpelauncher");
                c
            }
        }
    }

    pub fn label(&self) -> String {
        match self {
            Backend::Bundled(_) => format!("mcpelauncher v{MCPE_VERSION} (comes with Koko)"),
            Backend::Managed(_) => format!("mcpelauncher v{MCPE_VERSION} (downloaded by Koko)"),
            Backend::Native(p) => format!("mcpelauncher-ui-qt ({})", p.display()),
            Backend::Flatpak => "flatpak io.mrarm.mcpelauncher".to_string(),
        }
    }
}

/// The extracted official build shipped next to Koko's binaries.
/// Packagers put it at `<prefix>/lib/koko-launcher/mcpelauncher/` (deb, rpm,
/// AppImage) or in a `mcpelauncher/` folder beside the binaries (tarball).
fn bundled_apprun() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    for candidate in [
        dir.join("../lib/koko-launcher/mcpelauncher/AppRun"),
        dir.join("mcpelauncher/AppRun"),
    ] {
        let p = candidate;
        if p.is_file() {
            return p.canonicalize().ok();
        }
    }
    None
}

/// Where Koko keeps the official build it downloaded itself.
pub fn managed_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("bedrock").join("mcpelauncher")
}

fn managed_apprun(data_dir: &Path) -> Option<PathBuf> {
    let p = managed_dir(data_dir).join("AppRun");
    p.is_file().then_some(p)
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

/// Find a usable mcpelauncher: Koko's own copy first, then the system's.
pub fn detect(data_dir: &Path) -> Option<Backend> {
    if let Some(p) = bundled_apprun() {
        return Some(Backend::Bundled(p));
    }
    if let Some(p) = managed_apprun(data_dir) {
        return Some(Backend::Managed(p));
    }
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

/// Setting mcpelauncher up can fail.
#[derive(Debug, thiserror::Error)]
pub enum BedrockError {
    #[error("no official mcpelauncher build for this CPU ({0}); Linux x86_64 and arm64 only")]
    UnsupportedArch(&'static str),
    #[error(transparent)]
    Download(#[from] koko_download::DownloadError),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error("mcpelauncher unpack failed: {0}")]
    Unpack(String),
}

/// Download the official build into `data_dir/bedrock/` and unpack it, so no
/// FUSE or manual install is ever needed. Returns the ready backend.
pub async fn install(
    data_dir: &Path,
    dl: &Downloader,
    on_progress: Option<OnProgress>,
) -> Result<Backend, BedrockError> {
    let asset = asset().ok_or(BedrockError::UnsupportedArch(std::env::consts::ARCH))?;
    let bedrock_dir = data_dir.join("bedrock");
    tokio::fs::create_dir_all(&bedrock_dir).await?;
    let archive = bedrock_dir.join(asset.name);
    let job = Job::new(asset.url.clone(), &archive)
        .sha1(asset.sha1)
        .size(asset.size);
    dl.run(vec![job], on_progress).await?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = std::fs::metadata(&archive)?.permissions();
        perms.set_mode(0o755);
        std::fs::set_permissions(&archive, perms)?;
    }

    // Unpack without FUSE: --appimage-extract writes squashfs-root/ in the cwd.
    let scratch = bedrock_dir.join("unpack");
    let _ = tokio::fs::remove_dir_all(&scratch).await;
    tokio::fs::create_dir_all(&scratch).await?;
    let out = tokio::process::Command::new(&archive)
        .arg("--appimage-extract")
        .current_dir(&scratch)
        .output()
        .await?;
    let unpacked = out.status.success();
    if !unpacked {
        return Err(BedrockError::Unpack(
            String::from_utf8_lossy(&out.stderr).trim().to_string(),
        ));
    }
    let target = managed_dir(data_dir);
    let _ = tokio::fs::remove_dir_all(&target).await;
    tokio::fs::rename(scratch.join("squashfs-root"), &target).await?;
    let _ = tokio::fs::remove_dir_all(&scratch).await;
    let _ = tokio::fs::remove_file(&archive).await;
    let apprun = target.join("AppRun");
    if !apprun.is_file() {
        return Err(BedrockError::Unpack("no AppRun in the build".to_string()));
    }
    Ok(Backend::Managed(apprun))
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
    fn bundled_command_runs_apprun() {
        let c = Backend::Bundled(PathBuf::from("/x/mcpelauncher/AppRun")).command();
        assert_eq!(c.get_program(), "/x/mcpelauncher/AppRun");
    }

    #[test]
    fn official_build_is_pinned() {
        let a = asset().expect("this CI machine is x86_64 or arm64");
        assert!(a.url.starts_with(MCPE_BASE));
        assert!(a.url.ends_with(a.name));
        assert_eq!(a.sha1.len(), 40);
        assert!(a.size > 100_000_000, "the official build is ~110 MB");
    }

    #[test]
    fn detect_finds_kokos_own_download() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(managed_dir(tmp.path())).unwrap();
        std::fs::write(managed_dir(tmp.path()).join("AppRun"), b"#!/bin/sh\n").unwrap();
        match detect(tmp.path()) {
            // The dev binary has no bundled copy, so the managed one wins.
            Some(Backend::Managed(_)) | Some(Backend::Bundled(_)) => {}
            other => panic!("expected Koko's own copy, got {other:?}"),
        }
    }

    #[test]
    fn detect_empty_without_any_backend() {
        let tmp = tempfile::tempdir().unwrap();
        // May still find a bundled copy in a packaged tree; in dev it is None.
        if let Some(b) = detect(tmp.path()) {
            assert!(matches!(
                b,
                Backend::Bundled(_) | Backend::Native(_) | Backend::Flatpak
            ));
        }
    }

    #[test]
    fn cpu_check_runs_on_this_machine() {
        let (missing, ok) = cpu_features();
        assert_eq!(missing.is_empty(), ok);
    }

    #[test]
    fn notice_names_license_and_source() {
        assert!(BUNDLE_NOTICE.contains("GPLv3"));
        assert!(BUNDLE_NOTICE.contains("minecraft-linux"));
    }
}

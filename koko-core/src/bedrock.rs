//! Bedrock Edition support through the external mcpelauncher project
//! (https://github.com/minecraft-linux/mcpelauncher-manifest, GPLv3).
//!
//! Koko never downloads the game and never opens mcpelauncher's Qt window.
//! It runs only the headless `mcpelauncher-client` binary straight into the
//! game, against game files the owner imports from their own Minecraft
//! Bedrock APK (`mcpelauncher-extract`). Google Play sign-in and the game
//! download live in mcpelauncher's Qt UI, which Koko does not ship, so the
//! owner brings the APK from their own purchase. Koko ships or fetches the
//! project's official build, unmodified apart from dropping the Qt parts it
//! never runs. No mcpelauncher code is part of Koko's MIT sources.

use std::path::{Path, PathBuf};
use std::process::Command;

use koko_download::{Downloader, Job, OnProgress};

/// What the user needs to know before pressing play on a Bedrock instance.
pub const REQUIREMENTS: &str = "Bedrock Edition runs through the mcpelauncher project's \
headless client, with no Qt window. It needs the Minecraft: Bedrock APK from your own Google Play \
purchase (Koko cannot sign in to Google Play; import the APK once and Koko extracts it), \
a 64-bit x86 CPU with SSSE3/SSE4.1/SSE4.2/POPCNT, and OpenGL ES 3.0 for recent versions. \
Xbox Live sign-in needs mcpelauncher's Qt UI, so online Xbox features are not available \
from Koko. On ARM Linux upstream publishes an arm64 build, but Koko has not tested it; \
treat Bedrock there as unverified.";

/// Shown when mcpelauncher is not set up yet. Koko sets it up itself.
pub const INSTALL_HINT: &str =
    "press play and Koko downloads the official mcpelauncher build itself (one time)";

/// License honesty: whose code this is and where it comes from.
pub const BUNDLE_NOTICE: &str = "mcpelauncher is its own GPLv3 project by the minecraft-linux \
authors. Koko ships or downloads the project's official build, Qt window dropped \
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

/// A way to start the headless mcpelauncher client on this machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Backend {
    /// The trimmed official build shipped inside Koko's packages (tree root).
    Bundled(PathBuf),
    /// The trimmed official build Koko downloaded into its data dir (tree root).
    Managed(PathBuf),
    /// `mcpelauncher-client` on PATH (distro package or manual install).
    Native(PathBuf),
}

impl Backend {
    /// The headless client binary.
    pub fn client(&self) -> PathBuf {
        match self {
            Backend::Bundled(root) | Backend::Managed(root) => {
                root.join("usr/bin/mcpelauncher-client")
            }
            Backend::Native(p) => p.clone(),
        }
    }

    fn extract_bin(&self) -> PathBuf {
        match self {
            Backend::Bundled(root) | Backend::Managed(root) => {
                root.join("usr/bin/mcpelauncher-extract")
            }
            Backend::Native(p) => p
                .parent()
                .map(|d| d.join("mcpelauncher-extract"))
                .filter(|p| p.is_file())
                .or_else(|| on_path("mcpelauncher-extract"))
                .unwrap_or_else(|| PathBuf::from("mcpelauncher-extract")),
        }
    }

    fn apply_env(&self, c: &mut Command) {
        if let Backend::Bundled(root) | Backend::Managed(root) = self {
            let lib = root.join("usr/lib");
            let existing = std::env::var_os("LD_LIBRARY_PATH").unwrap_or_default();
            let mut paths = vec![lib];
            paths.extend(std::env::split_paths(&existing));
            if let Ok(joined) = std::env::join_paths(paths) {
                c.env("LD_LIBRARY_PATH", joined);
            }
        }
    }

    /// The command that runs the game straight from `game_dir`, no window of
    /// mcpelauncher's own.
    pub fn command(&self, game_dir: &Path) -> Command {
        let mut c = Command::new(self.client());
        self.apply_env(&mut c);
        c.arg("-dg").arg(game_dir);
        c
    }

    pub fn label(&self) -> String {
        match self {
            Backend::Bundled(_) => format!("mcpelauncher-client v{MCPE_VERSION} (comes with Koko)"),
            Backend::Managed(_) => {
                format!("mcpelauncher-client v{MCPE_VERSION} (downloaded by Koko)")
            }
            Backend::Native(p) => format!("mcpelauncher-client ({})", p.display()),
        }
    }
}

/// Where the extracted game files live.
pub fn game_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("bedrock").join("game")
}

/// Whether game files were imported already.
pub fn game_ready(data_dir: &Path) -> bool {
    std::fs::read_dir(game_dir(data_dir))
        .map(|mut d| d.next().is_some())
        .unwrap_or(false)
}

/// Extract the owner's own Minecraft Bedrock APK(s) into Koko's game dir.
pub async fn import_apk(
    backend: &Backend,
    data_dir: &Path,
    apks: &[PathBuf],
) -> Result<(), BedrockError> {
    if apks.is_empty() {
        return Err(BedrockError::Unpack("no APK given".into()));
    }
    for a in apks {
        let ok = a
            .extension()
            .map(|e| e.eq_ignore_ascii_case("apk"))
            .unwrap_or(false);
        if !ok || !a.is_file() {
            return Err(BedrockError::Unpack(format!(
                "{} is not an .apk file",
                a.display()
            )));
        }
    }
    let dest = game_dir(data_dir);
    let staging = data_dir.join("bedrock").join("game.new");
    let _ = tokio::fs::remove_dir_all(&staging).await;
    tokio::fs::create_dir_all(&staging).await?;
    let mut cmd = tokio::process::Command::new(backend.extract_bin());
    if let Backend::Bundled(root) | Backend::Managed(root) = backend {
        cmd.env("LD_LIBRARY_PATH", root.join("usr/lib"));
    }
    cmd.args(apks).arg(&staging);
    let out = cmd.output().await?;
    if !out.status.success() {
        let _ = tokio::fs::remove_dir_all(&staging).await;
        return Err(BedrockError::Unpack(format!(
            "mcpelauncher-extract failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    let _ = tokio::fs::remove_dir_all(&dest).await;
    tokio::fs::rename(&staging, &dest).await?;
    Ok(())
}

/// The extracted official build shipped next to Koko's binaries.
/// Packagers put it at `<prefix>/lib/koko-launcher/mcpelauncher/` (deb, rpm,
/// AppImage) or in a `mcpelauncher/` folder beside the binaries (tarball).
fn bundled_root() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    for candidate in [
        dir.join("../lib/koko-launcher/mcpelauncher"),
        dir.join("mcpelauncher"),
    ] {
        if candidate.join("usr/bin/mcpelauncher-client").is_file() {
            return candidate.canonicalize().ok();
        }
    }
    None
}

/// Where Koko keeps the official build it downloaded itself.
pub fn managed_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("bedrock").join("mcpelauncher")
}

fn managed_root(data_dir: &Path) -> Option<PathBuf> {
    let p = managed_dir(data_dir);
    p.join("usr/bin/mcpelauncher-client").is_file().then_some(p)
}

/// What Koko never runs: mcpelauncher's Qt window, its web engine and the
/// AppImage plumbing. Only the headless client, 32-bit client and extractor
/// stay.
pub const DROPPED_FROM_BUILD: &[&str] = &[
    "AppRun",
    "usr/bin/mcpelauncher-ui-qt",
    "usr/bin/msa-ui-qt",
    "usr/bin/mcpelauncher-webview",
    "usr/bin/appimageupdatetool",
    "usr/bin/qt.conf",
    "usr/qml",
    "usr/plugins",
    "usr/translations",
    "usr/resources",
    "usr/libexec",
    "usr/include",
    "usr/share",
    "apprun-hooks",
    "mcpelauncher-ui-qt.desktop",
    "mcpelauncher-ui-qt.svg",
    ".DirIcon",
];

/// Strip the Qt parts from an unpacked official build, leaving the headless client.
pub fn trim_to_headless(root: &Path) -> std::io::Result<()> {
    for rel in DROPPED_FROM_BUILD {
        let p = root.join(rel);
        if p.is_dir() {
            std::fs::remove_dir_all(&p)?;
        } else if p.exists() {
            std::fs::remove_file(&p)?;
        }
    }
    for lib_dir in ["usr/lib", "usr/lib32"] {
        if let Ok(rd) = std::fs::read_dir(root.join(lib_dir)) {
            for e in rd.flatten() {
                let n = e.file_name().to_string_lossy().into_owned();
                if n.starts_with("libQt5") || n.starts_with("libappimageupdate") {
                    let _ = std::fs::remove_file(e.path());
                }
            }
        }
    }
    Ok(())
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
    if let Some(p) = bundled_root() {
        return Some(Backend::Bundled(p));
    }
    if let Some(p) = managed_root(data_dir) {
        return Some(Backend::Managed(p));
    }
    on_path("mcpelauncher-client").map(Backend::Native)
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
    trim_to_headless(&target)?;
    if !target.join("usr/bin/mcpelauncher-client").is_file() {
        return Err(BedrockError::Unpack(
            "no mcpelauncher-client in the build".to_string(),
        ));
    }
    Ok(Backend::Managed(target))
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
    fn bundled_command_runs_the_headless_client() {
        let b = Backend::Bundled(PathBuf::from("/x/mcpelauncher"));
        let c = b.command(Path::new("/g"));
        assert_eq!(
            c.get_program(),
            "/x/mcpelauncher/usr/bin/mcpelauncher-client"
        );
        let args: Vec<_> = c.get_args().collect();
        assert_eq!(args, ["-dg", "/g"]);
        let env: Vec<_> = c.get_envs().collect();
        assert!(env.iter().any(|(k, _)| *k == "LD_LIBRARY_PATH"));
    }

    #[test]
    fn trim_removes_qt_and_keeps_the_client() {
        let tmp = tempfile::tempdir().unwrap();
        let r = tmp.path();
        std::fs::create_dir_all(r.join("usr/bin")).unwrap();
        std::fs::create_dir_all(r.join("usr/lib")).unwrap();
        std::fs::create_dir_all(r.join("usr/qml")).unwrap();
        for f in [
            "usr/bin/mcpelauncher-client",
            "usr/bin/mcpelauncher-ui-qt",
            "usr/lib/libQt5Core.so.5",
            "usr/lib/libcurl.so.4",
            "AppRun",
        ] {
            std::fs::write(r.join(f), b"x").unwrap();
        }
        trim_to_headless(r).unwrap();
        assert!(r.join("usr/bin/mcpelauncher-client").is_file());
        assert!(r.join("usr/lib/libcurl.so.4").is_file());
        assert!(!r.join("usr/bin/mcpelauncher-ui-qt").exists());
        assert!(!r.join("usr/lib/libQt5Core.so.5").exists());
        assert!(!r.join("usr/qml").exists());
        assert!(!r.join("AppRun").exists());
    }

    #[test]
    fn game_ready_only_after_import() {
        let tmp = tempfile::tempdir().unwrap();
        assert!(!game_ready(tmp.path()));
        std::fs::create_dir_all(game_dir(tmp.path())).unwrap();
        assert!(!game_ready(tmp.path()));
        std::fs::write(game_dir(tmp.path()).join("x"), b"1").unwrap();
        assert!(game_ready(tmp.path()));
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
        std::fs::create_dir_all(managed_dir(tmp.path()).join("usr/bin")).unwrap();
        std::fs::write(
            managed_dir(tmp.path()).join("usr/bin/mcpelauncher-client"),
            b"#!/bin/sh\n",
        )
        .unwrap();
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
            assert!(matches!(b, Backend::Bundled(_) | Backend::Native(_)));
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

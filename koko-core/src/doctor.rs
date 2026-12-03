//! Health checks behind `koko doctor`. Each check reports a plain result and, when it fails, what to do.

use crate::{instance::Instance, java, layout::Layout};
use koko_download::Downloader;
use std::fs;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Ok,
    Warn,
    Fail,
}

#[derive(Debug, Clone)]
pub struct Check {
    pub name: &'static str,
    pub level: Level,
    pub detail: String,
    /// What the user can do about it. Empty when the check passed.
    pub fix: String,
}

fn check(name: &'static str, level: Level, detail: impl Into<String>, fix: &str) -> Check {
    Check {
        name,
        level,
        detail: detail.into(),
        fix: fix.to_string(),
    }
}

/// Whether the data folder exists and can be written to.
pub fn data_dir(layout: &Layout) -> Check {
    let root = layout.root();
    if let Err(e) = fs::create_dir_all(root) {
        return check(
            "data folder",
            Level::Fail,
            format!("{}: {e}", root.display()),
            "Pick a folder you own with --data-dir or KOKO_DATA_DIR.",
        );
    }
    let probe = root.join(".koko-write-test");
    match fs::write(&probe, b"x").and_then(|()| fs::remove_file(&probe)) {
        Ok(()) => check("data folder", Level::Ok, root.display().to_string(), ""),
        Err(e) => check(
            "data folder",
            Level::Fail,
            format!("{} is not writable: {e}", root.display()),
            "Fix the folder permissions or choose another folder.",
        ),
    }
}

/// Java installs the launcher can see, and whether the common majors are covered.
pub async fn java_installs(layout: &Layout) -> Check {
    let found = java::detect(layout).await;
    if found.is_empty() {
        return check(
            "java",
            Level::Warn,
            "no Java found",
            "Nothing to do: Koko downloads the right Java the first time you play. Install one yourself to skip that.",
        );
    }
    let list: Vec<String> = found
        .iter()
        .map(|j| {
            format!(
                "{} ({})",
                j.major,
                if j.managed { "managed" } else { "system" }
            )
        })
        .collect();
    check("java", Level::Ok, list.join(", "), "")
}

/// Instances whose config cannot be read.
pub fn instances(layout: &Layout) -> Check {
    let all = Instance::list(&layout.instances());
    let bad: Vec<String> = all
        .iter()
        .filter_map(|r| r.as_ref().err().map(ToString::to_string))
        .collect();
    if bad.is_empty() {
        check(
            "instances",
            Level::Ok,
            format!("{} readable", all.len()),
            "",
        )
    } else {
        check(
            "instances",
            Level::Fail,
            bad.join("; "),
            "Open the instance folder and repair or delete the instance.cfg that fails to parse.",
        )
    }
}

/// Whether the launcher can reach Mojang's metadata server.
pub async fn network(dl: &Downloader) -> Check {
    match dl
        .get_text("https://piston-meta.mojang.com/mc/game/version_manifest_v2.json")
        .await
    {
        Ok(t) if t.contains("latest") => {
            check("network", Level::Ok, "Mojang metadata reachable", "")
        }
        Ok(_) => check(
            "network",
            Level::Warn,
            "Mojang metadata answered with something unexpected",
            "A proxy or captive portal may be in the way.",
        ),
        Err(e) => check(
            "network",
            Level::Fail,
            e.to_string(),
            "Check your connection, proxy and firewall.",
        ),
    }
}

pub async fn run_all(layout: &Layout, dl: &Downloader) -> Vec<Check> {
    vec![
        data_dir(layout),
        instances(layout),
        java_installs(layout).await,
        network(dl).await,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_dir_check_passes_on_a_temp_folder() {
        let t = tempfile::tempdir().unwrap();
        let c = data_dir(&Layout::new(t.path().to_path_buf()));
        assert_eq!(c.level, Level::Ok);
        assert!(!t.path().join(".koko-write-test").exists());
    }

    #[test]
    fn broken_instance_config_is_a_failure() {
        let t = tempfile::tempdir().unwrap();
        let layout = Layout::new(t.path().to_path_buf());
        let d = layout.instances().join("bad");
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join("instance.cfg"), "{{{ not a config").unwrap();
        assert_eq!(instances(&layout).level, Level::Fail);
    }
}

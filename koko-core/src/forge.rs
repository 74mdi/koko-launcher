//! Forge and NeoForge. Both ship an installer jar that downloads libraries and writes a version
//! profile. We run that installer against our own data folder, whose `libraries` and `versions`
//! folders have the layout the installer expects, then read the profile it wrote.

use crate::instance::LoaderKind;
use crate::{java, CoreError, Layout};
use koko_download::{Downloader, Job};
use std::path::{Path, PathBuf};

pub const FORGE_MAVEN: &str = "https://maven.minecraftforge.net/net/minecraftforge/forge";
pub const FORGE_PROMOS: &str =
    "https://files.minecraftforge.net/net/minecraftforge/forge/promotions_slim.json";
pub const NEOFORGE_MAVEN: &str = "https://maven.neoforged.net/releases/net/neoforged/neoforge";

fn dl_err(e: koko_download::DownloadError) -> CoreError {
    CoreError::Invalid(e.to_string())
}

/// `1.21.4` becomes `21.4.`, `1.21` becomes `21.0.`, and the year-style `26.3` stays `26.3.`.
pub fn neoforge_prefix(mc: &str) -> String {
    let parts: Vec<&str> = mc.split('.').collect();
    match parts.as_slice() {
        ["1", minor] => format!("{minor}.0."),
        ["1", minor, patch] => format!("{minor}.{patch}."),
        _ => format!("{mc}."),
    }
}

/// Versions from the NeoForge `maven-metadata.xml` that belong to `mc`, newest first.
pub fn parse_neoforge_versions(xml: &str, mc: &str) -> Vec<(String, bool)> {
    let prefix = neoforge_prefix(mc);
    let mut out: Vec<(String, bool)> = xml
        .split("<version>")
        .skip(1)
        .filter_map(|s| s.split("</version>").next())
        .filter(|v| v.starts_with(&prefix))
        .map(|v| (v.to_string(), !v.contains('-')))
        .collect();
    out.reverse();
    out
}

/// `promos` from Forge's promotions_slim.json: `<mc>-latest` and `<mc>-recommended`.
pub fn parse_forge_promos(json: &str, mc: &str) -> Result<Vec<(String, bool)>, CoreError> {
    let v: serde_json::Value =
        serde_json::from_str(json).map_err(|e| CoreError::Config(e.to_string()))?;
    let promos = v
        .get("promos")
        .ok_or_else(|| CoreError::Config("no promos".into()))?;
    let get = |k: &str| {
        promos
            .get(format!("{mc}-{k}"))
            .and_then(|x| x.as_str())
            .map(str::to_string)
    };
    let (latest, rec) = (get("latest"), get("recommended"));
    let mut out = Vec::new();
    if let Some(l) = &latest {
        out.push((l.clone(), rec.is_none() || rec.as_deref() == Some(l)));
    }
    if let Some(r) = rec {
        if latest.as_deref() != Some(&r) {
            out.push((r, true));
        }
    }
    Ok(out)
}

pub async fn versions(
    dl: &Downloader,
    kind: LoaderKind,
    mc: &str,
) -> Result<Vec<(String, bool)>, CoreError> {
    let list = match kind {
        LoaderKind::Forge => {
            parse_forge_promos(&dl.get_text(FORGE_PROMOS).await.map_err(dl_err)?, mc)?
        }
        LoaderKind::Neoforge => parse_neoforge_versions(
            &dl.get_text(&format!("{NEOFORGE_MAVEN}/maven-metadata.xml"))
                .await
                .map_err(dl_err)?,
            mc,
        ),
        _ => Vec::new(),
    };
    if list.is_empty() {
        return Err(CoreError::NotFound(format!(
            "no {} build for Minecraft {mc}",
            kind.label()
        )));
    }
    Ok(list)
}

pub fn installer_url(kind: LoaderKind, mc: &str, version: &str) -> String {
    match kind {
        LoaderKind::Neoforge => {
            format!("{NEOFORGE_MAVEN}/{version}/neoforge-{version}-installer.jar")
        }
        _ => format!("{FORGE_MAVEN}/{mc}-{version}/forge-{mc}-{version}-installer.jar"),
    }
}

/// The folder name the installer wrote under `versions/`, if any.
pub fn find_profile(layout: &Layout, kind: LoaderKind, version: &str) -> Option<String> {
    let want = if kind == LoaderKind::Neoforge {
        "neoforge"
    } else {
        "forge"
    };
    std::fs::read_dir(layout.versions())
        .ok()?
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .find(|n| {
            n.to_lowercase().contains(want)
                && n.contains(version)
                && layout.version_json(n).exists()
        })
}

/// Download the installer and run it once. Does nothing when the profile already exists.
pub async fn ensure_installed(
    layout: &Layout,
    dl: &Downloader,
    kind: LoaderKind,
    mc: &str,
    version: &str,
) -> Result<String, CoreError> {
    if let Some(id) = find_profile(layout, kind, version) {
        return Ok(id);
    }
    let url = installer_url(kind, mc, version);
    let jar: PathBuf = layout
        .cache()
        .join("installers")
        .join(url.rsplit('/').next().unwrap_or("installer.jar"));
    dl.run(vec![Job::new(&url, &jar)], None)
        .await
        .map_err(dl_err)?;

    let found = java::detect(layout).await;
    let java = match java::pick(&found, 17) {
        Some(j) => j.clone(),
        None => java::install_managed(layout, dl, java::ADOPTIUM_API, 21).await?,
    };
    std::fs::create_dir_all(layout.root())?;
    // The installer refuses a folder that is not a launcher folder.
    let profiles = layout.root().join("launcher_profiles.json");
    if !profiles.exists() {
        std::fs::write(&profiles, "{\"profiles\":{}}")?;
    }
    run_installer(&java.path, &jar, layout.root()).await?;
    find_profile(layout, kind, version).ok_or_else(|| {
        CoreError::Invalid("the installer finished but wrote no version profile".into())
    })
}

async fn run_installer(java: &Path, jar: &Path, target: &Path) -> Result<(), CoreError> {
    let out = tokio::process::Command::new(java)
        .arg("-jar")
        .arg(jar)
        .arg("--installClient")
        .arg(target)
        .output()
        .await?;
    if !out.status.success() {
        let tail: String = String::from_utf8_lossy(&out.stdout)
            .lines()
            .rev()
            .take(6)
            .collect::<Vec<_>>()
            .join("\n");
        return Err(CoreError::Invalid(format!(
            "the loader installer failed:\n{tail}"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neoforge_prefix_follows_the_mc_version() {
        assert_eq!(neoforge_prefix("1.21.4"), "21.4.");
        assert_eq!(neoforge_prefix("1.21"), "21.0.");
        assert_eq!(neoforge_prefix("26.3"), "26.3.");
    }

    #[test]
    fn neoforge_versions_are_filtered_and_newest_first() {
        let xml = "<versions><version>21.4.1</version><version>21.4.2-beta</version><version>21.1.9</version><version>21.4.10</version></versions>";
        let v = parse_neoforge_versions(xml, "1.21.4");
        assert_eq!(
            v,
            vec![
                ("21.4.10".to_string(), true),
                ("21.4.2-beta".to_string(), false),
                ("21.4.1".to_string(), true)
            ]
        );
    }

    #[test]
    fn forge_promos_mark_the_recommended_build_stable() {
        let j = r#"{"promos":{"1.20.1-latest":"47.4.29","1.20.1-recommended":"47.4.28","1.21.4-latest":"54.1.22","1.21.4-recommended":"54.1.22"}}"#;
        assert_eq!(
            parse_forge_promos(j, "1.20.1").unwrap(),
            vec![("47.4.29".into(), false), ("47.4.28".into(), true)]
        );
        assert_eq!(
            parse_forge_promos(j, "1.21.4").unwrap(),
            vec![("54.1.22".into(), true)]
        );
        assert!(parse_forge_promos(j, "1.2").unwrap().is_empty());
    }

    #[test]
    fn installer_urls() {
        assert_eq!(
            installer_url(LoaderKind::Forge, "1.20.1", "47.4.28"),
            "https://maven.minecraftforge.net/net/minecraftforge/forge/1.20.1-47.4.28/forge-1.20.1-47.4.28-installer.jar"
        );
        assert!(installer_url(LoaderKind::Neoforge, "1.21.4", "21.4.157")
            .ends_with("/21.4.157/neoforge-21.4.157-installer.jar"));
    }
}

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

const FORGE_MAVEN_METADATA: &str =
    "https://maven.minecraftforge.net/net/minecraftforge/forge/maven-metadata.xml";

/// The exact maven coordinate for `<mc>-<version>`, allowing an era suffix
/// (1.7.2-10.12.2.1161-mc172, 1.10-12.18.0.2000-1.10.0).
pub fn maven_version_in(metadata: &str, mc: &str, version: &str) -> Option<String> {
    let base = format!("{mc}-{version}");
    let mut prefixed = None;
    for line in metadata.lines() {
        let Some(v) = line
            .trim()
            .strip_prefix("<version>")
            .and_then(|l| l.strip_suffix("</version>"))
        else {
            continue;
        };
        if v == base {
            return None; // the plain coordinate exists, no lookup was needed
        }
        if prefixed.is_none() && v.starts_with(&format!("{base}-")) {
            prefixed = Some(v.to_string());
        }
    }
    prefixed
}

async fn resolve_maven_version(dl: &Downloader, mc: &str, version: &str) -> Option<String> {
    let text = dl.get_text(FORGE_MAVEN_METADATA).await.ok()?;
    maven_version_in(&text, mc, version)
        .map(|v| v.strip_prefix(&format!("{mc}-")).unwrap_or(&v).to_string())
}

/// Old Forge builds (1.7.x to 1.10) were published with the Minecraft version added again at the
/// end of the version, e.g. `1.7.10-10.13.4.1614-1.7.10`. Newest-style URL first, old style second.
pub fn installer_url_candidates(kind: LoaderKind, mc: &str, version: &str) -> Vec<String> {
    let mut out = vec![installer_url(kind, mc, version)];
    if kind == LoaderKind::Forge {
        let v = format!("{version}-{mc}");
        out.push(installer_url(kind, mc, &v));
    }
    out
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
        if generated_libs_present(layout, &id) {
            return Ok(id);
        }
        // An interrupted installer can leave the profile json without the
        // jars its processors generate (empty-url entries). Wipe and re-run.
        let _ = std::fs::remove_dir_all(layout.versions().join(&id));
    }
    let mut jar: PathBuf = PathBuf::new();
    let mut last_err = None;
    for url in installer_url_candidates(kind, mc, version) {
        jar = layout
            .cache()
            .join("installers")
            .join(url.rsplit('/').next().unwrap_or("installer.jar"));
        match dl.run(vec![Job::new(&url, &jar)], None).await {
            Ok(_) => {
                last_err = None;
                break;
            }
            Err(e) => last_err = Some(e),
        }
    }
    if last_err.is_some() {
        // Era-specific maven coordinates (1.7.2 -> -mc172, 1.10 -> -1.10.0):
        // resolve the real version string from the forge maven metadata.
        if let Some(v) = resolve_maven_version(dl, mc, version).await {
            let url = installer_url(kind, mc, &v);
            jar = layout
                .cache()
                .join("installers")
                .join(url.rsplit('/').next().unwrap_or("installer.jar"));
            if dl.run(vec![Job::new(&url, &jar)], None).await.is_ok() {
                last_err = None;
            }
        }
    }
    if let Some(e) = last_err {
        return Err(dl_err(e));
    }

    // Installers for Forge 1.7 to 1.11 cannot run headless; their install_profile.json already holds
    // the version json, so write that and let the launcher fetch the libraries.
    if let Some(id) = install_old_profile(layout, &jar)? {
        return Ok(id);
    }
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

/// Every jar the profile's processors were supposed to generate (library
/// entries with an empty download url) exists on disk.
fn generated_libs_present(layout: &Layout, id: &str) -> bool {
    let Ok(text) = std::fs::read_to_string(layout.version_json(id)) else {
        return false;
    };
    let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) else {
        return false;
    };
    v["libraries"]
        .as_array()
        .map(|libs| {
            libs.iter().all(|l| {
                let generated = l["downloads"]["artifact"]["url"].as_str() == Some("");
                if !generated {
                    return true;
                }
                l["name"]
                    .as_str()
                    .and_then(maven_rel_path)
                    .map(|rel| layout.libraries().join(rel).exists())
                    .unwrap_or(false)
            })
        })
        .unwrap_or(true)
}

/// Old-style installer: take `versionInfo` from install_profile.json as the version json.
/// Returns None when the installer is the new style (no `versionInfo`).
fn install_old_profile(layout: &Layout, jar: &Path) -> Result<Option<String>, CoreError> {
    let text = match read_zip_text(jar, "install_profile.json") {
        Some(t) => t,
        None => return Ok(None),
    };
    // The Forge jar itself is inside the installer, not on a server.
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) {
        let inst = &v["install"];
        if let (Some(coord), Some(file)) = (inst["path"].as_str(), inst["filePath"].as_str()) {
            if let Some(rel) = maven_rel_path(coord) {
                let dest = layout.libraries().join(rel);
                if !dest.exists() {
                    if let Some(bytes) = read_zip_bytes(jar, file) {
                        if let Some(parent) = dest.parent() {
                            std::fs::create_dir_all(parent)?;
                        }
                        std::fs::write(dest, bytes)?;
                    }
                }
            }
        }
    }
    old_profile_version(&text, |id, json| {
        let path = layout.version_json(id);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, json)?;
        Ok(())
    })
}

/// Pure part of [`install_old_profile`]: find `versionInfo`, hand its id and json to `write`.
pub fn old_profile_version(
    profile_json: &str,
    write: impl FnOnce(&str, &str) -> Result<(), CoreError>,
) -> Result<Option<String>, CoreError> {
    let v: serde_json::Value =
        serde_json::from_str(profile_json).map_err(|e| CoreError::Config(e.to_string()))?;
    let Some(info) = v.get("versionInfo") else {
        return Ok(None);
    };
    let id = info
        .get("id")
        .and_then(|x| x.as_str())
        .ok_or_else(|| CoreError::Invalid("install_profile.json has no version id".into()))?
        .to_string();
    write(&id, &info.to_string())?;
    Ok(Some(id))
}

/// `group:artifact:version` as `group/artifact/version/artifact-version.jar`.
pub fn maven_rel_path(coord: &str) -> Option<String> {
    let mut p = coord.split(':');
    let (g, a, v) = (p.next()?, p.next()?, p.next()?);
    let classifier = p.next().map(|c| format!("-{c}")).unwrap_or_default();
    Some(format!(
        "{}/{a}/{v}/{a}-{v}{classifier}.jar",
        g.replace('.', "/")
    ))
}

fn read_zip_bytes(jar: &Path, name: &str) -> Option<Vec<u8>> {
    use std::io::Read;
    let mut z = zip::ZipArchive::new(std::fs::File::open(jar).ok()?).ok()?;
    let mut f = z.by_name(name).ok()?;
    let mut out = Vec::new();
    f.read_to_end(&mut out).ok()?;
    Some(out)
}

fn read_zip_text(jar: &Path, name: &str) -> Option<String> {
    use std::io::Read;
    let mut z = zip::ZipArchive::new(std::fs::File::open(jar).ok()?).ok()?;
    let mut f = z.by_name(name).ok()?;
    let mut out = String::new();
    f.read_to_string(&mut out).ok()?;
    Some(out)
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
    fn old_installer_profile_gives_the_version_json() {
        let json = r#"{"install":{},"versionInfo":{"id":"1.7.10-Forge10.13.4.1614-1.7.10","libraries":[]}}"#;
        let mut got = None;
        let id = old_profile_version(json, |i, j| {
            got = Some((i.to_string(), j.to_string()));
            Ok(())
        })
        .unwrap();
        assert_eq!(id.as_deref(), Some("1.7.10-Forge10.13.4.1614-1.7.10"));
        assert!(got.unwrap().1.contains("libraries"));
        assert_eq!(
            old_profile_version(r#"{"data":{}}"#, |_, _| Ok(())).unwrap(),
            None
        );
    }

    #[test]
    fn maven_paths() {
        assert_eq!(
            maven_rel_path("net.minecraftforge:forge:1.7.10-10.13.4.1614-1.7.10").unwrap(),
            "net/minecraftforge/forge/1.7.10-10.13.4.1614-1.7.10/forge-1.7.10-10.13.4.1614-1.7.10.jar"
        );
        assert!(maven_rel_path("nope").is_none());
    }

    #[test]
    fn old_forge_has_a_second_installer_url() {
        let c = installer_url_candidates(LoaderKind::Forge, "1.7.10", "10.13.4.1614");
        assert_eq!(c.len(), 2);
        assert!(c[1].ends_with("forge-1.7.10-10.13.4.1614-1.7.10-installer.jar"));
        assert_eq!(
            installer_url_candidates(LoaderKind::Neoforge, "1.21.4", "21.4.1").len(),
            1
        );
    }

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

#[cfg(test)]
mod maven_version_tests {
    #[test]
    fn era_suffixed_coordinates_resolve() {
        let meta = "<metadata><versioning><versions>
<version>1.7.2-10.12.2.1147</version>
<version>1.7.2-10.12.2.1161-mc172</version>
<version>1.10-12.18.0.2000-1.10.0</version>
<version>1.21.1-52.1.20</version>
</versions></versioning></metadata>";
        assert_eq!(
            super::maven_version_in(meta, "1.7.2", "10.12.2.1161"),
            Some("1.7.2-10.12.2.1161-mc172".to_string())
        );
        assert_eq!(
            super::maven_version_in(meta, "1.10", "12.18.0.2000"),
            Some("1.10-12.18.0.2000-1.10.0".to_string())
        );
        // The plain coordinate exists: no suffixed lookup wanted.
        assert_eq!(super::maven_version_in(meta, "1.21.1", "52.1.20"), None);
        assert_eq!(super::maven_version_in(meta, "1.7.2", "10.12.2.9999"), None);
    }
}

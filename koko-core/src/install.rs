//! Resolving a version and downloading everything it needs: client jar, libraries, assets, log config.

use crate::instance::{Loader, LoaderKind};
use crate::layout::Layout;
use crate::CoreError;
use koko_download::{Downloader, Job, OnProgress};
use koko_meta::mojang::MANIFEST_URL;
use koko_meta::{Env, Manifest, VersionJson};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct Endpoints {
    pub manifest: String,
    pub resources: String,
    pub fabric_meta: String,
    pub quilt_meta: String,
    pub legacy_fabric_meta: String,
    pub babric_meta: String,
}

impl Default for Endpoints {
    fn default() -> Endpoints {
        Endpoints {
            manifest: MANIFEST_URL.to_string(),
            resources: "https://resources.download.minecraft.net".to_string(),
            fabric_meta: "https://meta.fabricmc.net/v2".to_string(),
            quilt_meta: "https://meta.quiltmc.org/v3".to_string(),
            legacy_fabric_meta: "https://meta.legacyfabric.net/v2".to_string(),
            babric_meta: "https://meta.babric.glass-launcher.net/v2".to_string(),
        }
    }
}

/// What the launcher needs from an install to build a command line.
#[derive(Debug, Clone)]
pub struct Prepared {
    pub version: VersionJson,
    /// Library jars in order, the client jar last.
    pub classpath: Vec<PathBuf>,
    pub assets_root: PathBuf,
    /// Set for old versions whose assets are read from a plain directory.
    pub legacy_assets_dir: Option<PathBuf>,
    pub logging_config: Option<PathBuf>,
    /// Legacy native jars with their exclude lists, to extract before launch.
    pub native_jars: Vec<(PathBuf, Vec<String>)>,
}

#[derive(Debug, Deserialize)]
struct AssetIndex {
    objects: BTreeMap<String, AssetObject>,
    #[serde(default)]
    map_to_resources: bool,
    #[serde(rename = "virtual", default)]
    is_virtual: bool,
}

#[derive(Debug, Deserialize)]
struct AssetObject {
    hash: String,
    size: u64,
}

pub struct Installer {
    pub layout: Layout,
    pub dl: Downloader,
    pub endpoints: Endpoints,
}

#[derive(Debug, Deserialize)]
struct LoaderListItem {
    loader: LoaderVer,
}
#[derive(Debug, Deserialize)]
struct LoaderVer {
    version: String,
    #[serde(default)]
    stable: bool,
}

/// Give the client jar the version's own name with a hard link (same bytes,
/// no extra disk), falling back to a copy across filesystems.
fn link_client_for_version(
    client_path: &std::path::Path,
    launch_client: &std::path::Path,
) -> Result<(), CoreError> {
    if let Some(dir) = launch_client.parent() {
        std::fs::create_dir_all(dir)?;
    }
    if !launch_client.exists() && std::fs::hard_link(client_path, launch_client).is_err() {
        std::fs::copy(client_path, launch_client)?;
    }
    Ok(())
}

/// Semver-ish ordering key for loader versions: numeric parts first, then a
/// prerelease tag sorts before the same version without one (0.20.0-beta.9 <
/// 0.20.0 < 0.20.1).
fn loader_version_key(v: &str) -> (Vec<u64>, u8, String) {
    let (core, pre) = match v.split_once('-') {
        Some((c, p)) => (c, p),
        None => (v, ""),
    };
    let nums = core
        .split('.')
        .map(|p| {
            p.chars()
                .take_while(|ch| ch.is_ascii_digit())
                .collect::<String>()
        })
        .map(|p| p.parse().unwrap_or(0))
        .collect::<Vec<u64>>();
    (nums, u8::from(pre.is_empty()), pre.to_string())
}

impl Installer {
    pub fn new(layout: Layout, dl: Downloader) -> Installer {
        let dl = dl
            .with_verified_cache(&layout.cache().join("verified.tsv"))
            .with_shared_store(&layout.cache().join("store"));
        Installer {
            layout,
            dl,
            endpoints: Endpoints::default(),
        }
    }

    pub async fn manifest(&self) -> Result<Manifest, CoreError> {
        let text = self
            .dl
            .get_text(&self.endpoints.manifest)
            .await
            .map_err(dl)?;
        // Keep a copy so the version picker works offline.
        let cache = self.layout.cache().join("version_manifest.json");
        let _ = tokio::fs::create_dir_all(self.layout.cache()).await;
        let _ = tokio::fs::write(&cache, &text).await;
        Manifest::parse(&text).map_err(meta)
    }

    /// The manifest from disk if we ever fetched it, for offline use.
    pub fn cached_manifest(&self) -> Option<Manifest> {
        let text =
            std::fs::read_to_string(self.layout.cache().join("version_manifest.json")).ok()?;
        Manifest::parse(&text).ok()
    }

    async fn vanilla(&self, mc: &str) -> Result<VersionJson, CoreError> {
        let path = self.layout.version_json(mc);
        let manifest = match self.manifest().await {
            Ok(m) => m,
            Err(e) => {
                // Offline: an already downloaded version still works.
                if let Ok(text) = std::fs::read_to_string(&path) {
                    return VersionJson::parse(&text).map_err(meta);
                }
                return Err(e);
            }
        };
        let entry = manifest.find(mc).map_err(meta)?;
        let job = Job::new(&entry.url, &path).sha1(&entry.sha1);
        self.dl.run(vec![job], None).await.map_err(dl)?;
        VersionJson::parse(&std::fs::read_to_string(&path)?).map_err(meta)
    }

    /// Loader versions for a Minecraft version, newest first. Fabric, Quilt, Forge and NeoForge.
    pub async fn loader_versions(
        &self,
        kind: LoaderKind,
        mc: &str,
    ) -> Result<Vec<(String, bool)>, CoreError> {
        let base = match kind {
            LoaderKind::Fabric => &self.endpoints.fabric_meta,
            LoaderKind::Quilt => &self.endpoints.quilt_meta,
            LoaderKind::LegacyFabric => &self.endpoints.legacy_fabric_meta,
            LoaderKind::Babric => &self.endpoints.babric_meta,
            LoaderKind::Vanilla => return Ok(Vec::new()),
            LoaderKind::LiteLoader => {
                let text = self
                    .dl
                    .get_text(crate::liteloader::VERSIONS_URL)
                    .await
                    .map_err(dl)?;
                return Ok(crate::liteloader::parse_build(&text, mc)?
                    .map(|b| vec![(b.version, true)])
                    .unwrap_or_default());
            }
            LoaderKind::Forge | LoaderKind::Neoforge => {
                return crate::forge::versions(&self.dl, kind, mc).await
            }
        };
        let text = self
            .dl
            .get_text(&format!("{base}/versions/loader/{mc}"))
            .await
            .map_err(dl)?;
        let items: Vec<LoaderListItem> =
            serde_json::from_str(&text).map_err(|e| CoreError::Config(e.to_string()))?;
        // Fabric orders its list itself and flags stable builds; only Quilt
        // (no flags at all) needs us to sort.
        let has_flags = items.iter().any(|i| i.loader.stable);
        let mut out: Vec<(String, bool)> = items
            .into_iter()
            .map(|i| {
                // Quilt's meta has no stable flag at all (serde default false),
                // which made every build "unstable" and let a beta win the
                // default slot. A build with no prerelease tag is stable.
                let stable = i.loader.stable || !i.loader.version.contains('-');
                (i.loader.version, stable)
            })
            .collect();
        // Quilt's list is not sorted either; present newest first.
        if !has_flags {
            out.sort_by_key(|e| std::cmp::Reverse(loader_version_key(&e.0)));
        }
        Ok(out)
    }

    async fn resolve_liteloader(
        &self,
        mc: &str,
        loader: &Loader,
        vanilla: VersionJson,
    ) -> Result<VersionJson, CoreError> {
        use crate::liteloader as ll;
        let text = self.dl.get_text(ll::VERSIONS_URL).await.map_err(dl)?;
        let build = ll::parse_build(&text, mc)?
            .ok_or_else(|| CoreError::Invalid(format!("LiteLoader has no build for {mc}")))?;
        if !loader.version.is_empty() && loader.version != build.version {
            return Err(CoreError::Invalid(format!(
                "LiteLoader {} is not available for {mc}; the build is {}",
                loader.version, build.version
            )));
        }
        let jar = self.layout.libraries().join(
            koko_meta::Library::maven_path(&format!("{}:{}", ll::ARTEFACT, build.version), None)
                .map_err(meta)?,
        );
        if !jar.exists() {
            let xml = self
                .dl
                .get_text(&ll::metadata_url(&build.version))
                .await
                .map_err(dl)?;
            let stem = ll::snapshot_file_stem(&xml, &build.version)
                .ok_or_else(|| CoreError::Config("bad liteloader snapshot metadata".into()))?;
            self.dl
                .run(
                    vec![Job::new(ll::jar_url(&build.version, &stem), &jar)],
                    None,
                )
                .await
                .map_err(dl)?;
        }
        let args = vanilla.minecraft_arguments.clone().ok_or_else(|| {
            CoreError::Invalid("LiteLoader needs a Minecraft version up to 1.12.2".into())
        })?;
        let profile = ll::profile(&build, mc, &args)?;
        Ok(profile.merged_over(vanilla))
    }

    /// The version to launch: vanilla, or the loader profile merged over vanilla.
    pub async fn resolve(&self, mc: &str, loader: &Loader) -> Result<VersionJson, CoreError> {
        let vanilla = self.vanilla(mc).await?;
        let base = match loader.kind {
            LoaderKind::Vanilla => return Ok(vanilla),
            LoaderKind::LiteLoader => return self.resolve_liteloader(mc, loader, vanilla).await,
            LoaderKind::Fabric => &self.endpoints.fabric_meta,
            LoaderKind::Quilt => &self.endpoints.quilt_meta,
            LoaderKind::LegacyFabric => &self.endpoints.legacy_fabric_meta,
            LoaderKind::Babric => &self.endpoints.babric_meta,
            LoaderKind::Forge | LoaderKind::Neoforge => {
                if loader.version.is_empty() {
                    return Err(CoreError::Invalid("pick a loader version".into()));
                }
                let id = crate::forge::ensure_installed(
                    &self.layout,
                    &self.dl,
                    loader.kind,
                    mc,
                    &loader.version,
                )
                .await?;
                let text = std::fs::read_to_string(self.layout.version_json(&id))?;
                let profile = VersionJson::parse(&text).map_err(meta)?;
                return Ok(profile.merged_over(vanilla));
            }
        };
        if loader.version.is_empty() {
            return Err(CoreError::Invalid("pick a loader version".into()));
        }
        let url = format!(
            "{base}/versions/loader/{mc}/{}/profile/json",
            loader.version
        );
        let text = self.dl.get_text(&url).await.map_err(dl)?;
        let profile = VersionJson::parse(&text).map_err(meta)?;
        // Keep the profile on disk, so the instance can start without the meta server.
        let p = self.layout.version_json(&profile.id);
        if let Some(parent) = p.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&p, &text)?;
        Ok(profile.merged_over(vanilla))
    }

    /// Download the client jar, libraries, assets and log config for `version`.
    pub async fn install(
        &self,
        version: VersionJson,
        vanilla_id: &str,
        game_dir: &std::path::Path,
        on_progress: Option<OnProgress>,
    ) -> Result<Prepared, CoreError> {
        let env = Env::current();
        let libs = self.layout.libraries();
        let mut jobs: Vec<Job> = Vec::new();
        let mut classpath: Vec<PathBuf> = Vec::new();

        for f in version.classpath_files(&env).map_err(meta)? {
            let mut j = Job::new(&f.url, libs.join(&f.path));
            if let Some(h) = &f.sha1 {
                j = j.sha1(h);
            }
            if let Some(s) = f.size {
                j = j.size(s);
            }
            classpath.push(libs.join(&f.path));
            jobs.push(j);
        }
        let mut native_jars = Vec::new();
        for (f, exclude) in version.natives_files(&env).map_err(meta)? {
            let mut j = Job::new(&f.url, libs.join(&f.path));
            if let Some(h) = &f.sha1 {
                j = j.sha1(h);
            }
            native_jars.push((libs.join(&f.path), exclude));
            jobs.push(j);
        }

        let client = version
            .downloads
            .client
            .clone()
            .ok_or_else(|| CoreError::Invalid("version has no client jar".into()))?;
        let client_path = self.layout.version_jar(vanilla_id);
        jobs.push(
            Job::new(&client.url, &client_path)
                .sha1(&client.sha1)
                .size(client.size),
        );
        // The official launcher names the client jar after the version that
        // owns the JSON, and loader configs pattern-match that name: forge's
        // -DignoreList ends with ${version_name}.jar. Launching forge with
        // the jar named after vanilla (1.20.1.jar) let SecureJarHandler
        // module-ize it as _1._20._1, conflicting with forge's minecraft
        // module (ResolutionException at startup). Give the jar the
        // version's own name; linked into place after the download below.
        let launch_client = if version.id != vanilla_id {
            self.layout.version_jar(&version.id)
        } else {
            client_path.clone()
        };
        classpath.push(launch_client.clone());

        let mut logging_config = None;
        if let Some(l) = version.logging.as_ref().and_then(|l| l.client.as_ref()) {
            let p = self.layout.assets().join("log_configs").join(&l.file.id);
            jobs.push(
                Job::new(&l.file.url, &p)
                    .sha1(&l.file.sha1)
                    .size(l.file.size),
            );
            logging_config = Some(p);
        }

        let idx_ref = version
            .asset_index
            .clone()
            .ok_or_else(|| CoreError::Invalid("version has no asset index".into()))?;
        let idx_path = self
            .layout
            .assets()
            .join("indexes")
            .join(format!("{}.json", idx_ref.id));
        // The index first, because it tells us which objects to fetch.
        self.dl
            .run(
                vec![Job::new(&idx_ref.url, &idx_path)
                    .sha1(&idx_ref.sha1)
                    .size(idx_ref.size)],
                None,
            )
            .await
            .map_err(dl)?;
        let index: AssetIndex = serde_json::from_str(&std::fs::read_to_string(&idx_path)?)
            .map_err(|e| CoreError::Config(e.to_string()))?;
        let objects = self.layout.assets().join("objects");
        let mut seen = std::collections::BTreeSet::new();
        for o in index.objects.values() {
            if !seen.insert(o.hash.clone()) || o.hash.len() < 2 {
                continue;
            }
            let prefix = &o.hash[..2];
            jobs.push(
                Job::new(
                    format!("{}/{prefix}/{}", self.endpoints.resources, o.hash),
                    objects.join(prefix).join(&o.hash),
                )
                .sha1(&o.hash)
                .size(o.size),
            );
        }

        self.dl.run(jobs, on_progress).await.map_err(dl)?;

        if launch_client != client_path {
            link_client_for_version(&client_path, &launch_client)?;
        }

        let legacy_assets_dir = if index.map_to_resources || index.is_virtual {
            let target = if index.map_to_resources {
                game_dir.join("resources")
            } else {
                self.layout.assets().join("virtual").join(&idx_ref.id)
            };
            for (name, o) in &index.objects {
                let src = objects.join(&o.hash[..2.min(o.hash.len())]).join(&o.hash);
                let dest = target.join(name);
                if dest.exists() {
                    continue;
                }
                if let Some(parent) = dest.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                std::fs::copy(&src, &dest)?;
            }
            Some(target)
        } else {
            None
        };

        Ok(Prepared {
            version,
            classpath,
            assets_root: self.layout.assets(),
            legacy_assets_dir,
            logging_config,
            native_jars,
        })
    }
}

fn dl(e: koko_download::DownloadError) -> CoreError {
    CoreError::Invalid(e.to_string())
}
fn meta(e: koko_meta::MetaError) -> CoreError {
    CoreError::Invalid(e.to_string())
}

#[cfg(test)]
mod tests {
    use super::loader_version_key;

    #[test]
    fn loader_versions_sort_newest_first_with_prerelease_last() {
        let mut v = vec![
            "0.20.0-beta.9".to_string(),
            "0.19.2".to_string(),
            "0.24.0".to_string(),
            "0.23.1".to_string(),
            "0.20.0".to_string(),
        ];
        v.sort_by_key(|e| std::cmp::Reverse(loader_version_key(e)));
        assert_eq!(
            v,
            vec!["0.24.0", "0.23.1", "0.20.0", "0.20.0-beta.9", "0.19.2"]
        );
    }
}

#[cfg(test)]
mod client_link_tests {
    #[test]
    fn version_named_client_hard_links_the_vanilla_jar() {
        let dir = std::env::temp_dir().join(format!("koko-link-{}", std::process::id()));
        let vanilla = dir.join("versions/1.20.1/1.20.1.jar");
        let forge = dir.join("versions/1.20.1-forge-47.4.28/1.20.1-forge-47.4.28.jar");
        std::fs::create_dir_all(vanilla.parent().unwrap()).unwrap();
        std::fs::write(&vanilla, b"client").unwrap();
        super::link_client_for_version(&vanilla, &forge).unwrap();
        assert_eq!(std::fs::read(&forge).unwrap(), b"client");
        // A second install is a no-op, not an error.
        super::link_client_for_version(&vanilla, &forge).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }
}

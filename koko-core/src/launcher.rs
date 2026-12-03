//! From an instance and a signed-in account to a running game.

use crate::install::{Installer, Prepared};
use crate::instance::Instance;
use crate::java::{self, JavaInstall};
use crate::{CoreError, Layout};
use koko_download::OnProgress;
use koko_launch::{Account, LaunchCommand, LaunchSpec};
use koko_meta::Env;
use std::collections::HashMap;
use std::path::Path;

pub const LAUNCHER_NAME: &str = "koko-launcher";

pub struct Ready {
    pub command: LaunchCommand,
    pub env: HashMap<String, String>,
    pub java: JavaInstall,
    /// Plain notes about helpers that were skipped.
    pub notes: Vec<String>,
}

/// Extra JVM flag presets from the settings page.
pub fn preset_args(name: &str) -> Vec<String> {
    match name {
        "performance" => [
            "-XX:+UseG1GC",
            "-XX:+ParallelRefProcEnabled",
            "-XX:MaxGCPauseMillis=200",
            "-XX:+UnlockExperimentalVMOptions",
            "-XX:+DisableExplicitGC",
            "-XX:G1NewSizePercent=30",
            "-XX:G1MaxNewSizePercent=40",
            "-XX:G1HeapRegionSize=8M",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect(),
        "modded" => [
            "-XX:+UseG1GC",
            "-XX:+UnlockExperimentalVMOptions",
            "-XX:G1NewSizePercent=20",
            "-XX:G1ReservePercent=20",
            "-XX:MaxGCPauseMillis=50",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect(),
        _ => Vec::new(),
    }
}

/// Split a line of JVM arguments the way a shell would for simple cases: spaces, and double or single quotes.
pub fn split_args(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quote: Option<char> = None;
    let mut has = false;
    for c in s.chars() {
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (Some(_), c) => cur.push(c),
            (None, '"') | (None, '\'') => {
                quote = Some(c);
                has = true;
            }
            (None, c) if c.is_whitespace() => {
                if has || !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                    has = false;
                }
            }
            (None, c) => cur.push(c),
        }
    }
    if has || !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// Install what is missing, pick Java (downloading a managed one if none fits), extract natives and build the command.
pub async fn prepare(
    layout: &Layout,
    installer: &Installer,
    inst: &Instance,
    account: Account,
    join_server: Option<String>,
    on_progress: Option<OnProgress>,
) -> Result<Ready, CoreError> {
    let cfg = &inst.config;
    let version = installer.resolve(&cfg.mc_version, &cfg.loader).await?;
    let prepared: Prepared = installer
        .install(version, &cfg.mc_version, &inst.game_dir(), on_progress)
        .await?;

    let java = if !cfg.java_path.is_empty() {
        java::probe(Path::new(&cfg.java_path), false)
            .await
            .ok_or_else(|| CoreError::Invalid(format!("{} is not a working Java", cfg.java_path)))?
    } else {
        let need = prepared.version.required_java();
        let found = java::detect(layout).await;
        match java::pick(&found, need) {
            Some(j) => j.clone(),
            None => java::install_managed(layout, &installer.dl, java::ADOPTIUM_API, need).await?,
        }
    };

    let natives_dir = inst.meta_dir().join("natives");
    let _ = std::fs::remove_dir_all(&natives_dir);
    for (jar, exclude) in &prepared.native_jars {
        koko_launch::natives::extract(jar, &natives_dir, exclude)
            .map_err(|e| CoreError::Invalid(e.to_string()))?;
    }
    std::fs::create_dir_all(&natives_dir)?;
    std::fs::create_dir_all(inst.game_dir())?;

    let spec = LaunchSpec {
        java: java.path.clone(),
        version: prepared.version.clone(),
        game_dir: inst.game_dir(),
        assets_root: prepared.assets_root.clone(),
        libraries_dir: layout.libraries(),
        natives_dir,
        classpath: prepared.classpath.clone(),
        min_mem_mb: cfg.min_mem_mb,
        max_mem_mb: cfg.max_mem_mb.or_else(|| {
            // Nothing chosen: size the heap from RAM and the number of mods.
            let mods = std::fs::read_dir(inst.game_dir().join("mods"))
                .map(|d| d.flatten().count())
                .unwrap_or(0);
            Some(crate::tune::suggest_mem_mb(crate::tune::total_ram_mb(), mods) as u32)
        }),
        extra_jvm: cfg.jvm_args.clone(),
        extra_game: Vec::new(),
        width: cfg.width,
        height: cfg.height,
        account,
        launcher_name: LAUNCHER_NAME.into(),
        launcher_version: env!("CARGO_PKG_VERSION").into(),
        logging_config: prepared.logging_config.clone(),
        join_server,
        legacy_assets_dir: prepared.legacy_assets_dir.clone(),
    };
    let mut command = koko_launch::command::build(&spec, &Env::current())
        .map_err(|e| CoreError::Invalid(e.to_string()))?;
    if !cfg.wrapper.is_empty() {
        let mut parts = split_args(&cfg.wrapper);
        if !parts.is_empty() {
            let program = parts.remove(0);
            parts.push(command.program.display().to_string());
            parts.extend(std::mem::take(&mut command.args));
            command.program = program.into();
            command.args = parts;
        }
    }
    let helpers = crate::wrappers::compose(
        &cfg.tools,
        cfg.force_x11,
        cfg!(target_os = "linux"),
        crate::wrappers::on_path,
    );
    if !helpers.prefix.is_empty() {
        let mut parts = helpers.prefix;
        let program = parts.remove(0);
        parts.push(command.program.display().to_string());
        parts.extend(std::mem::take(&mut command.args));
        command.program = program.into();
        command.args = parts;
    }
    let mut env: HashMap<String, String> = helpers.env;
    // The instance's own variables win over a helper's.
    env.extend(cfg.env.iter().map(|(k, v)| (k.clone(), v.clone())));
    Ok(Ready {
        command,
        env,
        java,
        notes: helpers.notes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_quoted_arguments() {
        assert_eq!(
            split_args("-Xmx2G -Dname=\"a b\" 'c d'"),
            vec!["-Xmx2G", "-Dname=a b", "c d"]
        );
        assert_eq!(split_args("  "), Vec::<String>::new());
        assert_eq!(split_args("\"\""), vec![""]);
    }

    #[test]
    fn presets() {
        assert!(preset_args("performance").contains(&"-XX:+UseG1GC".to_string()));
        assert!(preset_args("vanilla").is_empty());
    }
}

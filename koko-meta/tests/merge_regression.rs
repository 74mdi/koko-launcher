//! Regression: merging a loader profile over a vanilla version must not drop
//! the vanilla natives. Mojang's 1.14 JSON ships `org.lwjgl:lwjgl:3.2.1` twice:
//! the first entry has only the jar, the second carries the natives classifiers.
//! Deduping parent libraries against each other kept the stripped entry and the
//! game crashed with `Failed to locate library: liblwjgl.so` (found in the
//! overnight QA matrix, fabric 1.14).
use koko_meta::mojang::VersionJson;
use koko_meta::rules::Env;

const VANILLA: &str = r#"{
  "id": "1.14",
  "type": "release",
  "mainClass": "net.minecraft.client.main.Main",
  "assetIndex": {"id": "1.14", "sha1": "aa", "size": 1, "url": "https://example.invalid/idx.json", "totalSize": 1},
  "downloads": {"client": {"sha1": "bb", "size": 1, "url": "https://example.invalid/client.jar"}},
  "libraries": [
    {"name": "org.lwjgl:lwjgl:3.2.1",
     "downloads": {"artifact": {"path": "org/lwjgl/lwjgl/3.2.1/lwjgl-3.2.1.jar", "sha1": "cc", "size": 1, "url": "https://example.invalid/lwjgl.jar"}}},
    {"name": "org.lwjgl:lwjgl:3.2.1",
     "natives": {"linux": "natives-linux", "osx": "natives-macos", "windows": "natives-windows"},
     "downloads": {
       "artifact": {"path": "org/lwjgl/lwjgl/3.2.1/lwjgl-3.2.1.jar", "sha1": "cc", "size": 1, "url": "https://example.invalid/lwjgl.jar"},
       "classifiers": {
         "natives-linux": {"path": "org/lwjgl/lwjgl/3.2.1/lwjgl-3.2.1-natives-linux.jar", "sha1": "dd", "size": 1, "url": "https://example.invalid/lwjgl-natives-linux.jar"}
       }}}
  ]
}"#;

const LOADER: &str = r#"{
  "id": "fabric-loader-0.20.1-1.14",
  "inheritsFrom": "1.14",
  "mainClass": "net.fabricmc.loader.impl.launch.knot.KnotClient",
  "libraries": [
    {"name": "net.fabricmc:fabric-loader:0.20.1", "url": "https://maven.fabricmc.net/"}
  ]
}"#;

#[test]
fn merge_keeps_vanilla_natives_entries() {
    let vanilla = VersionJson::parse(VANILLA).unwrap();
    let loader = VersionJson::parse(LOADER).unwrap();
    let env = Env::current();
    let merged = loader.merged_over(vanilla);
    let natives = merged.natives_files(&env).unwrap();
    assert_eq!(natives.len(), 1, "merged version lost its natives");
    assert_eq!(
        natives[0].0.path,
        "org/lwjgl/lwjgl/3.2.1/lwjgl-3.2.1-natives-linux.jar"
    );
}

#[test]
fn loader_library_still_replaces_vanilla() {
    let vanilla = VersionJson::parse(VANILLA).unwrap();
    let loader_json = LOADER.replace(
        r#""name": "net.fabricmc:fabric-loader:0.20.1""#,
        r#""name": "org.lwjgl:lwjgl:9.9.9""#,
    );
    let loader = VersionJson::parse(&loader_json).unwrap();
    let merged = loader.merged_over(vanilla);
    let lwjgl: Vec<_> = merged
        .libraries
        .iter()
        .filter(|l| l.name.starts_with("org.lwjgl:lwjgl:"))
        .collect();
    assert_eq!(
        lwjgl.len(),
        1,
        "loader's lwjgl must replace the vanilla one"
    );
    assert_eq!(lwjgl[0].name, "org.lwjgl:lwjgl:9.9.9");
}

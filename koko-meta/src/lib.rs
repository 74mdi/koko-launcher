#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used, clippy::panic))]
//! Version metadata for Minecraft and the mod loaders.
//!
//! Pure data and parsing. No network and no disk here, so every part is testable with fixtures.

pub mod mojang;
pub mod rules;

pub use mojang::{
    ArgValue, Argument, Artifact, AssetIndexRef, JavaVersion, Library, LibraryDownloads, Manifest,
    ManifestEntry, VersionJson, VersionKind,
};
pub use rules::{Env, Os, Rule, RuleAction};

#[derive(Debug, thiserror::Error)]
pub enum MetaError {
    #[error("bad json: {0}")]
    Json(#[from] serde_json::Error),
    #[error("version {0} not found")]
    NotFound(String),
    #[error("{0}")]
    Invalid(String),
}

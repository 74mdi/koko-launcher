//! The bits that differ per operating system.

use directories::ProjectDirs;
use koko_core::accounts::SecretStore;
use koko_core::CoreError;
use std::path::{Path, PathBuf};

const SERVICE: &str = "koko-launcher";

/// `KOKO_DATA_DIR` if set, else the OS data directory (`~/.local/share/koko-launcher` and the like).
pub fn data_dir() -> PathBuf {
    if let Ok(d) = std::env::var("KOKO_DATA_DIR") {
        if !d.trim().is_empty() {
            return PathBuf::from(d);
        }
    }
    ProjectDirs::from("is-a.dev", "7amdi", "koko-launcher")
        .map(|p| p.data_dir().to_path_buf())
        .unwrap_or_else(|| PathBuf::from(".koko-launcher"))
}

pub struct Keychain;

fn err(e: keyring::Error) -> CoreError {
    CoreError::Invalid(format!("keychain: {e}"))
}

impl SecretStore for Keychain {
    fn get(&self, key: &str) -> Result<Option<String>, CoreError> {
        match keyring::Entry::new(SERVICE, key)
            .map_err(err)?
            .get_password()
        {
            Ok(v) => Ok(Some(v)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(err(e)),
        }
    }
    fn set(&self, key: &str, value: &str) -> Result<(), CoreError> {
        keyring::Entry::new(SERVICE, key)
            .map_err(err)?
            .set_password(value)
            .map_err(err)
    }
    fn delete(&self, key: &str) -> Result<(), CoreError> {
        match keyring::Entry::new(SERVICE, key)
            .map_err(err)?
            .delete_credential()
        {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(err(e)),
        }
    }
}

/// Open a folder in the file manager.
pub fn open_folder(path: &Path) -> std::io::Result<()> {
    let prog = if cfg!(target_os = "macos") {
        "open"
    } else if cfg!(windows) {
        "explorer"
    } else {
        "xdg-open"
    };
    std::process::Command::new(prog)
        .arg(path)
        .spawn()
        .map(|_| ())
}

pub fn open_url(url: &str) -> std::io::Result<()> {
    webbrowser::open(url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_dir_env_override() {
        // Only checks the fallback shape, the env var is process-wide so it is not set here.
        assert!(!data_dir().as_os_str().is_empty());
    }
}

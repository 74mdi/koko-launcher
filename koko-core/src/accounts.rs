//! Signed-in accounts. Names and ids live in `accounts.json`, refresh tokens only in the system keychain.

use crate::CoreError;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Mutex;

/// Where secrets go. The real one is the OS keychain, see `koko-platform`.
pub trait SecretStore: Send + Sync {
    fn get(&self, key: &str) -> Result<Option<String>, CoreError>;
    fn set(&self, key: &str, value: &str) -> Result<(), CoreError>;
    fn delete(&self, key: &str) -> Result<(), CoreError>;
}

/// For tests and for `--no-keychain` runs. Lives only as long as the process.
#[derive(Default)]
pub struct MemoryStore(Mutex<BTreeMap<String, String>>);

impl SecretStore for MemoryStore {
    fn get(&self, key: &str) -> Result<Option<String>, CoreError> {
        Ok(self
            .0
            .lock()
            .map_err(|_| CoreError::Invalid("lock".into()))?
            .get(key)
            .cloned())
    }
    fn set(&self, key: &str, value: &str) -> Result<(), CoreError> {
        self.0
            .lock()
            .map_err(|_| CoreError::Invalid("lock".into()))?
            .insert(key.into(), value.into());
        Ok(())
    }
    fn delete(&self, key: &str) -> Result<(), CoreError> {
        self.0
            .lock()
            .map_err(|_| CoreError::Invalid("lock".into()))?
            .remove(key);
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountRecord {
    pub uuid: String,
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Accounts {
    pub accounts: Vec<AccountRecord>,
    /// UUID of the account used by default.
    #[serde(default)]
    pub active: String,
}

fn key(uuid: &str) -> String {
    format!("refresh-token:{uuid}")
}

impl Accounts {
    pub fn load(path: &Path) -> Result<Accounts, CoreError> {
        match std::fs::read_to_string(path) {
            Ok(t) => serde_json::from_str(&t)
                .map_err(|e| CoreError::Config(format!("{}: {e}", path.display()))),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Accounts::default()),
            Err(e) => Err(e.into()),
        }
    }

    pub fn save(&self, path: &Path) -> Result<(), CoreError> {
        if let Some(p) = path.parent() {
            std::fs::create_dir_all(p)?;
        }
        let tmp = path.with_extension("json.tmp");
        std::fs::write(
            &tmp,
            serde_json::to_string_pretty(self).map_err(|e| CoreError::Config(e.to_string()))?,
        )?;
        std::fs::rename(tmp, path)?;
        Ok(())
    }

    /// Add or update an account and keep its refresh token in the store. The first account becomes active.
    pub fn upsert(
        &mut self,
        rec: AccountRecord,
        refresh_token: &str,
        store: &dyn SecretStore,
    ) -> Result<(), CoreError> {
        store.set(&key(&rec.uuid), refresh_token)?;
        if self.active.is_empty() {
            self.active = rec.uuid.clone();
        }
        match self.accounts.iter_mut().find(|a| a.uuid == rec.uuid) {
            Some(a) => *a = rec,
            None => self.accounts.push(rec),
        }
        Ok(())
    }

    pub fn refresh_token(
        &self,
        uuid: &str,
        store: &dyn SecretStore,
    ) -> Result<Option<String>, CoreError> {
        store.get(&key(uuid))
    }

    pub fn active_account(&self) -> Option<&AccountRecord> {
        self.accounts
            .iter()
            .find(|a| a.uuid == self.active)
            .or_else(|| self.accounts.first())
    }

    pub fn remove(&mut self, uuid: &str, store: &dyn SecretStore) -> Result<(), CoreError> {
        store.delete(&key(uuid))?;
        self.accounts.retain(|a| a.uuid != uuid);
        if self.active == uuid {
            self.active = self
                .accounts
                .first()
                .map(|a| a.uuid.clone())
                .unwrap_or_default();
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rec(u: &str, n: &str) -> AccountRecord {
        AccountRecord {
            uuid: u.into(),
            name: n.into(),
        }
    }

    #[test]
    fn tokens_stay_out_of_the_file() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("accounts.json");
        let store = MemoryStore::default();
        let mut a = Accounts::default();
        a.upsert(rec("u1", "Steve"), "SECRET-REFRESH", &store)
            .unwrap();
        a.save(&p).unwrap();
        let on_disk = std::fs::read_to_string(&p).unwrap();
        assert!(!on_disk.contains("SECRET-REFRESH"));
        let back = Accounts::load(&p).unwrap();
        assert_eq!(back.active_account().unwrap().name, "Steve");
        assert_eq!(
            back.refresh_token("u1", &store).unwrap().as_deref(),
            Some("SECRET-REFRESH")
        );
    }

    #[test]
    fn remove_moves_the_active_account_and_clears_the_token() {
        let store = MemoryStore::default();
        let mut a = Accounts::default();
        a.upsert(rec("u1", "A"), "t1", &store).unwrap();
        a.upsert(rec("u2", "B"), "t2", &store).unwrap();
        assert_eq!(a.active, "u1");
        a.remove("u1", &store).unwrap();
        assert_eq!(a.active, "u2");
        assert_eq!(a.refresh_token("u1", &store).unwrap(), None);
        a.upsert(rec("u2", "B2"), "t2b", &store).unwrap();
        assert_eq!(a.accounts.len(), 1);
        assert_eq!(a.accounts[0].name, "B2");
    }
}

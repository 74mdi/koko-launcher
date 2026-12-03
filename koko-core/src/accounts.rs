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

/// Microsoft is the real way in. Offline is a developer testing account,
/// only ever added next to a real Microsoft account.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AccountKind {
    #[default]
    Microsoft,
    Offline,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountRecord {
    pub uuid: String,
    pub name: String,
    #[serde(default)]
    pub kind: AccountKind,
}

/// The UUID Minecraft itself gives an offline player, so worlds and
/// servers see the same id as the real game would.
pub fn offline_uuid(name: &str) -> String {
    use md5::Digest;
    let mut h = md5::Md5::new();
    h.update(format!("OfflinePlayer:{name}").as_bytes());
    let out = h.finalize();
    let mut b: [u8; 16] = out.into();
    b[6] = (b[6] & 0x0f) | 0x30; // version 3 (name-based md5)
    b[8] = (b[8] & 0x3f) | 0x80; // ietf variant
    b.iter().map(|x| format!("{x:02x}")).collect()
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

    /// Offline accounts exist for developer testing and only alongside a
    /// real Microsoft account (the owner's rule).
    pub fn has_microsoft(&self) -> bool {
        self.accounts
            .iter()
            .any(|a| a.kind == AccountKind::Microsoft)
    }

    /// Add a developer testing account. It becomes the active one so it can
    /// be used right away; it cannot join online-mode servers.
    pub fn add_offline(&mut self, name: &str) -> Result<AccountRecord, CoreError> {
        if !self.has_microsoft() {
            return Err(CoreError::Invalid(
                "sign in with Microsoft first: offline accounts are for testing alongside a real account"
                    .into(),
            ));
        }
        let name = name.trim();
        if name.len() < 3
            || name.len() > 16
            || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        {
            return Err(CoreError::Invalid(
                "a player name is 3-16 letters, digits or _".into(),
            ));
        }
        let rec = AccountRecord {
            uuid: offline_uuid(name),
            name: name.to_string(),
            kind: AccountKind::Offline,
        };
        match self.accounts.iter_mut().find(|a| a.uuid == rec.uuid) {
            Some(a) => *a = rec.clone(),
            None => self.accounts.push(rec.clone()),
        }
        self.active = rec.uuid.clone();
        Ok(rec)
    }

    pub fn set_active(&mut self, uuid: &str) -> bool {
        if self.accounts.iter().any(|a| a.uuid == uuid) {
            self.active = uuid.to_string();
            true
        } else {
            false
        }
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

    #[test]
    fn offline_needs_a_microsoft_account_first() {
        let mut a = Accounts::default();
        assert!(a.add_offline("DevTest").is_err());
        a.accounts.push(rec("u1", "Steve"));
        let r = a.add_offline("DevTest").unwrap();
        assert_eq!(r.kind, AccountKind::Offline);
        assert_eq!(a.active, r.uuid);
        assert!(a.add_offline("x").is_err(), "name too short");
        assert!(a.add_offline("bad name!").is_err(), "bad chars");
    }

    #[test]
    fn offline_uuid_matches_minecrafts_scheme() {
        // name-based md5 UUID of "OfflinePlayer:<name>", no dashes
        let u = offline_uuid("DevTest");
        assert_eq!(u.len(), 32);
        assert_eq!(u.chars().nth(12), Some('3'));
        assert!(matches!(u.chars().nth(16), Some('8' | '9' | 'a' | 'b')));
    }

    #[test]
    fn set_active_only_for_known_accounts() {
        let mut a = Accounts::default();
        a.accounts.push(rec("u1", "Steve"));
        assert!(a.set_active("u1"));
        assert_eq!(a.active, "u1");
        assert!(!a.set_active("nope"));
    }

    fn rec(u: &str, n: &str) -> AccountRecord {
        AccountRecord {
            uuid: u.into(),
            name: n.into(),
            kind: AccountKind::Microsoft,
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

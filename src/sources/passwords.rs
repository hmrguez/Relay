use super::{Kind, Source};
use anyhow::{Context, Result};
use sha2::{Digest, Sha256};

pub struct Keychain;

pub(super) trait PasswordStore {
    fn read(&self, account: &str) -> Result<String>;
    fn write(&self, account: &str, password: &str) -> Result<()>;
}

#[cfg(target_os = "macos")]
mod mac {
    use super::*;
    use security_framework::passwords::*;

    const SERVICE: &str = "dev.relay.ide.postgresql";

    impl PasswordStore for Keychain {
        fn read(&self, account: &str) -> Result<String> {
            let options = PasswordOptions::new_generic_password(SERVICE, account);
            Ok(String::from_utf8(generic_password(options)?)?)
        }

        fn write(&self, account: &str, password: &str) -> Result<()> {
            Ok(set_generic_password(SERVICE, account, password.as_bytes())?)
        }
    }

    impl Keychain {
        pub fn delete(account: &str) -> Result<()> {
            match delete_generic_password(SERVICE, account) {
                Ok(()) => Ok(()),
                Err(e) if e.code() == -25300 => Ok(()), // errSecItemNotFound
                Err(e) => Err(e.into()),
            }
        }
    }
}

#[cfg(not(target_os = "macos"))]
impl PasswordStore for Keychain {
    fn read(&self, _: &str) -> Result<String> {
        anyhow::bail!("Keychain unavailable")
    }
    fn write(&self, _: &str, _: &str) -> Result<()> {
        anyhow::bail!("Keychain unavailable")
    }
}

#[cfg(not(target_os = "macos"))]
impl Keychain {
    pub fn delete(_: &str) -> Result<()> {
        anyhow::bail!("Keychain unavailable")
    }
}

impl Source {
    // Bind the random connection ID to the destination. Editing a host or
    // downgrading SSL must never silently send a saved password elsewhere.
    fn account(&self, id: &str) -> String {
        let target = [&self.host, &self.port, &self.user, &self.mode];
        let digest = Sha256::digest(serde_json::to_vec(&target).unwrap());
        format!("{id}-{digest:x}")
    }

    pub fn saved_account(&self) -> Option<String> {
        if self.kind != Kind::Postgres {
            return None;
        }
        self.credential_id.as_ref().map(|id| self.account(id))
    }

    pub(super) fn connection_password(&self, store: &impl PasswordStore) -> Result<Option<String>> {
        if !self.password.is_empty() {
            return Ok(Some(self.password.clone()));
        }
        self.saved_account()
            .map(|account| {
                store.read(&account).context(
                    "Cannot read the saved password from Keychain. Enter it again or use .pgpass.",
                )
            })
            .transpose()
    }

    // Write a fresh item only after psql authenticates. The old one remains
    // usable until the project file has been atomically replaced.
    pub fn stage_password(&mut self) -> Result<Option<String>> {
        self.stage(&Keychain)
    }

    fn stage(&mut self, store: &impl PasswordStore) -> Result<Option<String>> {
        if self.kind != Kind::Postgres || self.password.is_empty() {
            return Ok(None);
        }
        let id = uuid::Uuid::new_v4().to_string();
        let account = self.account(&id);
        store
            .write(&account, &self.password)
            .context("Could not save the password in Keychain")?;
        self.credential_id = Some(id);
        self.password = String::new();
        Ok(Some(account))
    }
}

#[cfg(test)]
mod tests;

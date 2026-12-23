use super::*;
use std::{cell::RefCell, collections::HashMap};

#[derive(Default)]
struct Store(RefCell<HashMap<String, String>>);

impl PasswordStore for Store {
    fn read(&self, account: &str) -> Result<String> {
        self.0.borrow().get(account).cloned().context("missing")
    }
    fn write(&self, account: &str, password: &str) -> Result<()> {
        self.0.borrow_mut().insert(account.into(), password.into());
        Ok(())
    }
}

#[test]
fn saved_password_survives_reload_and_rename_without_ever_entering_json() -> Result<()> {
    let store = Store::default();
    let mut source = Source::blank(Kind::Postgres);
    let secret = "  demo secret 🍐  ";
    source.password = secret.into();
    assert_eq!(source.connection_password(&store)?.as_deref(), Some(secret));
    assert!(store.0.borrow().is_empty());
    let first = source.stage(&store)?.unwrap();
    assert!(source.password.is_empty());
    let json = serde_json::to_string(&source)?;
    assert!(!json.contains(secret));
    let mut restored: Source = serde_json::from_str(&json)?;
    restored.name = "Renamed".into();
    assert_eq!(
        restored.connection_password(&store)?.as_deref(),
        Some(secret)
    );
    assert!(restored.stage(&store)?.is_none());
    restored.host = "other.example".into();
    assert!(restored.connection_password(&store).is_err());
    restored.password = "replacement".into();
    let replacement = restored.stage(&store)?.unwrap();
    assert_ne!(replacement, first);
    assert_eq!(store.read(&first)?, secret);
    assert_eq!(
        restored.connection_password(&store)?.as_deref(),
        Some("replacement")
    );
    Ok(())
}

#[test]
fn duplicate_connections_are_independent_and_blank_uses_libpq() -> Result<()> {
    let store = Store::default();
    let legacy = serde_json::to_string(&Source::blank(Kind::Postgres))?;
    assert!(!legacy.contains("credential_id"));
    let mut source: Source = serde_json::from_str(&legacy)?;
    assert!(source.connection_password(&store)?.is_none());
    assert!(source.stage(&store)?.is_none());
    let mut other = source.clone();
    source.password = "one".into();
    other.password = "two".into();
    assert_ne!(source.stage(&store)?, other.stage(&store)?);
    assert_eq!(source.connection_password(&store)?.as_deref(), Some("one"));
    assert_eq!(other.connection_password(&store)?.as_deref(), Some("two"));
    other.credential_id = None;
    assert!(other.connection_password(&store)?.is_none());
    assert!(Source::blank(Kind::S3).stage(&store)?.is_none());
    Ok(())
}

#[test]
#[cfg(target_os = "macos")]
#[ignore = "creates and removes a disposable macOS Keychain item"]
fn mac_keychain_round_trip() -> Result<()> {
    let mut s = Source::blank(Kind::Postgres);
    s.password = "relay-test-only".into();
    let account = s.stage_password()?.unwrap();
    let restored: Source = serde_json::from_slice(&serde_json::to_vec(&s)?)?;
    let read = restored.connection_password(&Keychain);
    Keychain::delete(&account)?;
    assert_eq!(read?.as_deref(), Some("relay-test-only"));
    assert!(restored.connection_password(&Keychain).is_err());
    Keychain::delete(&account)
}

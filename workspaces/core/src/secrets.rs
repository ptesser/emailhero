use keyring::{Entry, Error};
use thiserror::Error as ThisError;

#[derive(Debug, ThisError)]
#[error("the system keychain failed: {0}")]
pub struct SecretError(String);

/// Where tokens and client secrets live: never in SQLite, nor in an export.
pub trait SecretStore {
    fn get(&self, name: &str) -> Result<Option<String>, SecretError>;
    fn set(&self, name: &str, secret: &str) -> Result<(), SecretError>;
    /// Succeeds when there is nothing to delete.
    fn delete(&self, name: &str) -> Result<(), SecretError>;
}

/// macOS Keychain, Windows Credential Manager or the Linux Secret Service.
pub struct SystemKeychain {
    service: String,
}

impl SystemKeychain {
    pub fn new(service: impl Into<String>) -> Self {
        Self {
            service: service.into(),
        }
    }

    fn entry(&self, name: &str) -> Result<Entry, SecretError> {
        Entry::new(&self.service, name).map_err(failed)
    }
}

fn failed(error: Error) -> SecretError {
    SecretError(error.to_string())
}

impl SecretStore for SystemKeychain {
    fn get(&self, name: &str) -> Result<Option<String>, SecretError> {
        match self.entry(name)?.get_password() {
            Ok(secret) => Ok(Some(secret)),
            Err(Error::NoEntry) => Ok(None),
            Err(error) => Err(failed(error)),
        }
    }

    fn set(&self, name: &str, secret: &str) -> Result<(), SecretError> {
        self.entry(name)?.set_password(secret).map_err(failed)
    }

    fn delete(&self, name: &str) -> Result<(), SecretError> {
        match self.entry(name)?.delete_credential() {
            Ok(()) | Err(Error::NoEntry) => Ok(()),
            Err(error) => Err(failed(error)),
        }
    }
}

#[cfg(test)]
pub mod testing {
    use super::{SecretError, SecretStore};
    use std::{cell::RefCell, collections::HashMap};

    #[derive(Default)]
    pub struct MemorySecrets(pub RefCell<HashMap<String, String>>);

    impl SecretStore for MemorySecrets {
        fn get(&self, name: &str) -> Result<Option<String>, SecretError> {
            Ok(self.0.borrow().get(name).cloned())
        }

        fn set(&self, name: &str, secret: &str) -> Result<(), SecretError> {
            self.0.borrow_mut().insert(name.into(), secret.into());
            Ok(())
        }

        fn delete(&self, name: &str) -> Result<(), SecretError> {
            self.0.borrow_mut().remove(name);
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "writes to the keychain of this computer"]
    fn keeps_replaces_and_deletes_a_secret() {
        let keychain = SystemKeychain::new("email-enhancer-test");
        keychain.set("probe", "one").unwrap();
        keychain.set("probe", "two").unwrap();
        assert_eq!(keychain.get("probe").unwrap().as_deref(), Some("two"));
        keychain.delete("probe").unwrap();
        keychain.delete("probe").unwrap();
        assert_eq!(keychain.get("probe").unwrap(), None);
    }
}

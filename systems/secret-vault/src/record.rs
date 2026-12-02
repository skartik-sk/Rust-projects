#[allow(unused_imports)]
use crate::{HardwareBackend, MockHardwareBackend, SecretBytes, VaultError, signature_key};
#[allow(unused_imports)]
use std::{collections::HashMap, fmt, sync::Mutex, time::SystemTime};
#[allow(unused_imports)]
use thiserror::Error;
#[allow(unused_imports)]
use zeroize::Zeroize;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VaultMetadata {
    pub name: String,
    pub created_by: String,
    pub created_at: SystemTime,
    pub secret_len: usize,
}
#[derive(Clone, PartialEq, Eq)]
pub struct VaultRecord {
    pub metadata: VaultMetadata,
    secret: SecretBytes,
}
impl VaultRecord {
    pub fn new(
        name: impl Into<String>,
        secret: SecretBytes,
        created_by: impl Into<String>,
    ) -> Self {
        let secret_len = secret.expose_secret().len();
        Self {
            metadata: VaultMetadata {
                name: name.into(),
                created_by: created_by.into(),
                created_at: SystemTime::now(),
                secret_len,
            },
            secret,
        }
    }

    pub fn expose_secret(&self) -> &[u8] {
        self.secret.expose_secret()
    }
}
impl fmt::Debug for VaultRecord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("VaultRecord")
            .field("metadata", &self.metadata)
            .field("secret", &"<redacted>")
            .finish()
    }
}

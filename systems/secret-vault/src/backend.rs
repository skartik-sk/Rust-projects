#[allow(unused_imports)]
use crate::{SecretBytes, VaultError, VaultMetadata, VaultRecord};
#[allow(unused_imports)]
use std::{collections::HashMap, fmt, sync::Mutex, time::SystemTime};
#[allow(unused_imports)]
use thiserror::Error;
#[allow(unused_imports)]
use zeroize::Zeroize;

pub trait HardwareBackend {
    fn put(&self, record: VaultRecord) -> Result<(), VaultError>;
    fn get(&self, name: &str) -> Option<VaultRecord>;
    fn delete(&self, name: &str) -> Result<(), VaultError>;
    fn sign(&self, name: &str, message: &[u8]) -> Result<Vec<u8>, VaultError>;
}
#[derive(Debug, Default)]
pub struct MockHardwareBackend {
    records: Mutex<HashMap<String, VaultRecord>>,
}
impl HardwareBackend for MockHardwareBackend {
    fn put(&self, record: VaultRecord) -> Result<(), VaultError> {
        let mut records = self.records.lock().map_err(|_| VaultError::LockPoisoned)?;
        records.insert(record.metadata.name.clone(), record);
        Ok(())
    }

    fn get(&self, name: &str) -> Option<VaultRecord> {
        self.records.lock().ok()?.get(name).cloned()
    }

    fn delete(&self, name: &str) -> Result<(), VaultError> {
        let mut records = self.records.lock().map_err(|_| VaultError::LockPoisoned)?;
        records.remove(name);
        Ok(())
    }

    fn sign(&self, name: &str, message: &[u8]) -> Result<Vec<u8>, VaultError> {
        let records = self.records.lock().map_err(|_| VaultError::LockPoisoned)?;
        let record = records.get(name).ok_or(VaultError::NotFound)?;

        let mut hasher = blake3::Hasher::new_keyed(&signature_key(record.expose_secret()));
        hasher.update(name.as_bytes());
        hasher.update(message);
        Ok(hasher.finalize().as_bytes().to_vec())
    }
}
pub(crate) fn signature_key(secret: &[u8]) -> [u8; 32] {
    *blake3::hash(secret).as_bytes()
}

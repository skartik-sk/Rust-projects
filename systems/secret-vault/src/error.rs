#[allow(unused_imports)]
use crate::{
    HardwareBackend, MockHardwareBackend, SecretBytes, VaultMetadata, VaultRecord, signature_key,
};
#[allow(unused_imports)]
use std::{collections::HashMap, fmt, sync::Mutex, time::SystemTime};
#[allow(unused_imports)]
use thiserror::Error;
#[allow(unused_imports)]
use zeroize::Zeroize;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum VaultError {
    #[error("secret not found")]
    NotFound,
    #[error("backend lock poisoned")]
    LockPoisoned,
}

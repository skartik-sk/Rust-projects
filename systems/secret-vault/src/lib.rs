mod backend;
mod error;
mod record;
mod secret;

pub(crate) use backend::signature_key;
pub use backend::{HardwareBackend, MockHardwareBackend};
pub use error::VaultError;
pub use record::{VaultMetadata, VaultRecord};
pub use secret::SecretBytes;

#[cfg(test)]
mod tests;

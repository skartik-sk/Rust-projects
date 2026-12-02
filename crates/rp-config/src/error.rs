#[allow(unused_imports)]
use crate::{AppConfig, load_toml_file};
#[allow(unused_imports)]
use serde::de::DeserializeOwned;
#[allow(unused_imports)]
use std::{fs, path::Path};
#[allow(unused_imports)]
use thiserror::Error as ThisError;

pub type Result<T, E = ConfigError> = std::result::Result<T, E>;
#[derive(Debug, ThisError)]
pub enum ConfigError {
    #[error("failed to read config: {0}")]
    Io(#[from] std::io::Error),
    #[error("failed to parse config: {0}")]
    Parse(#[from] toml::de::Error),
    #[error("invalid config: {0}")]
    Validation(String),
}

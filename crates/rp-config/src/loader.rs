#[allow(unused_imports)]
use crate::{ConfigError, Result};
#[allow(unused_imports)]
use serde::de::DeserializeOwned;
#[allow(unused_imports)]
use std::{fs, path::Path};
#[allow(unused_imports)]
use thiserror::Error as ThisError;

pub trait AppConfig: Sized {
    fn validate(&self) -> Result<()> {
        Ok(())
    }
}
pub fn load_toml_file<T>(path: impl AsRef<Path>) -> Result<T>
where
    T: AppConfig + DeserializeOwned,
{
    let contents = fs::read_to_string(path)?;
    let config = toml::from_str::<T>(&contents)?;
    config.validate()?;
    Ok(config)
}

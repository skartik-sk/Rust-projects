mod error;
mod loader;

pub use error::{ConfigError, Result};
pub use loader::{AppConfig, load_toml_file};

#[cfg(test)]
mod tests;

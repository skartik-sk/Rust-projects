use crate::*;
use serde::Deserialize;
use std::fs;

#[derive(Debug, Deserialize, PartialEq)]
struct ServiceConfig {
    name: String,
    workers: usize,
}

impl AppConfig for ServiceConfig {
    fn validate(&self) -> Result<(), ConfigError> {
        if self.workers == 0 {
            return Err(ConfigError::Validation(
                "workers must be greater than zero".into(),
            ));
        }
        Ok(())
    }
}

#[test]
fn load_toml_file_deserializes_and_validates_config() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("app.toml");
    fs::write(&path, "name = 'api'\nworkers = 4\n").expect("write config");

    let config: ServiceConfig = load_toml_file(&path).expect("load config");

    assert_eq!(
        config,
        ServiceConfig {
            name: "api".into(),
            workers: 4,
        }
    );
}

#[test]
fn load_toml_file_returns_validation_errors() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("app.toml");
    fs::write(&path, "name = 'api'\nworkers = 0\n").expect("write config");

    let err = load_toml_file::<ServiceConfig>(&path).expect_err("validation error");

    assert!(matches!(err, ConfigError::Validation(message) if message.contains("workers")));
}

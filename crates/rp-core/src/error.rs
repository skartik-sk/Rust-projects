#[allow(unused_imports)]
use crate::{Clock, DeterministicClock, NodeId, RequestId, SystemClock};
#[allow(unused_imports)]
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use std::{
    fmt,
    sync::Mutex,
    time::{Duration, SystemTime},
};
#[allow(unused_imports)]
use thiserror::Error as ThisError;
#[allow(unused_imports)]
use uuid::Uuid;

pub type Result<T, E = Error> = std::result::Result<T, E>;
#[derive(Debug, ThisError)]
pub enum Error {
    #[error("invalid input: {message}")]
    InvalidInput { message: String },
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("internal error: {message}")]
    Internal { message: String },
}
impl Error {
    pub fn invalid_input(message: impl Into<String>) -> Self {
        Self::InvalidInput {
            message: message.into(),
        }
    }

    pub fn internal(message: impl Into<String>) -> Self {
        Self::Internal {
            message: message.into(),
        }
    }
}

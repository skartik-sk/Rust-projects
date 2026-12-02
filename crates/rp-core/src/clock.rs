#[allow(unused_imports)]
use crate::{Error, NodeId, RequestId, Result};
#[allow(unused_imports)]
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use std::{
    fmt,
    sync::{Arc, Mutex},
    time::{Duration, SystemTime},
};
#[allow(unused_imports)]
use thiserror::Error as ThisError;
#[allow(unused_imports)]
use uuid::Uuid;

pub trait Clock: Send + Sync {
    fn now(&self) -> SystemTime;
}
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemClock;
impl Clock for SystemClock {
    fn now(&self) -> SystemTime {
        SystemTime::now()
    }
}
#[derive(Debug, Clone)]
pub struct DeterministicClock {
    now: Arc<Mutex<SystemTime>>,
}
impl DeterministicClock {
    pub fn new(now: SystemTime) -> Self {
        Self {
            now: Arc::new(Mutex::new(now)),
        }
    }

    pub fn set(&self, now: SystemTime) {
        *self.now.lock().expect("deterministic clock mutex poisoned") = now;
    }

    pub fn advance(&self, duration: Duration) {
        let mut now = self.now.lock().expect("deterministic clock mutex poisoned");
        *now += duration;
    }
}
impl Clock for DeterministicClock {
    fn now(&self) -> SystemTime {
        *self.now.lock().expect("deterministic clock mutex poisoned")
    }
}

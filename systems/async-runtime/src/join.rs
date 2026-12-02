#[allow(unused_imports)]
use crate::{BoxFuture, Message, Runtime, Task, block_on, spawn};
#[allow(unused_imports)]
use std::{
    future::Future,
    pin::Pin,
    sync::{Arc, Condvar, Mutex, mpsc},
    task::{Context, Poll, Wake, Waker},
    thread,
};

pub(crate) struct JoinState<T> {
    pub(crate) result: Mutex<Option<T>>,
    pub(crate) waker: Mutex<Option<Waker>>,
    pub(crate) ready: Condvar,
}

impl<T> JoinState<T> {
    pub(crate) fn new() -> Self {
        Self {
            result: Mutex::new(None),
            waker: Mutex::new(None),
            ready: Condvar::new(),
        }
    }

    pub(crate) fn complete(&self, value: T) {
        *self.result.lock().expect("join result mutex poisoned") = Some(value);
        if let Some(waker) = self.waker.lock().expect("join waker mutex poisoned").take() {
            waker.wake();
        }
        self.ready.notify_all();
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JoinError;
impl std::fmt::Display for JoinError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("task result is unavailable")
    }
}
impl std::error::Error for JoinError {}
pub struct JoinHandle<T> {
    pub(crate) state: Arc<JoinState<T>>,
}
impl<T> JoinHandle<T> {
    /// Blocks the current thread until the spawned task completes.
    pub fn join(self) -> Result<T, JoinError> {
        let mut guard = self.state.result.lock().map_err(|_| JoinError)?;
        loop {
            if let Some(value) = guard.take() {
                return Ok(value);
            }
            guard = self.state.ready.wait(guard).map_err(|_| JoinError)?;
        }
    }
}
impl<T> Future for JoinHandle<T> {
    type Output = Result<T, JoinError>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let mut result = self.state.result.lock().map_err(|_| JoinError)?;
        if let Some(value) = result.take() {
            Poll::Ready(Ok(value))
        } else {
            *self.state.waker.lock().map_err(|_| JoinError)? = Some(cx.waker().clone());
            Poll::Pending
        }
    }
}

#[allow(unused_imports)]
use crate::{JoinError, JoinHandle, JoinState, Runtime, block_on, spawn};
#[allow(unused_imports)]
use std::{
    future::Future,
    pin::Pin,
    sync::{Arc, Condvar, Mutex, mpsc},
    task::{Context, Poll, Wake, Waker},
    thread,
};

pub(crate) type BoxFuture = Pin<Box<dyn Future<Output = ()> + Send + 'static>>;

pub(crate) enum Message {
    Run(Arc<Task>),
    Shutdown,
}

pub(crate) struct Task {
    pub(crate) future: Mutex<Option<BoxFuture>>,
    pub(crate) sender: mpsc::Sender<Message>,
}

impl Task {
    pub(crate) fn poll(self: Arc<Self>) {
        let waker: Waker = self.clone().into();
        let mut cx = Context::from_waker(&waker);
        let mut slot = self.future.lock().expect("task mutex poisoned");

        if let Some(mut future) = slot.take()
            && future.as_mut().poll(&mut cx).is_pending()
        {
            *slot = Some(future);
        }
    }

    pub(crate) fn schedule(self: &Arc<Self>) {
        let _ = self.sender.send(Message::Run(self.clone()));
    }
}
impl Wake for Task {
    fn wake(self: Arc<Self>) {
        self.schedule();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        self.schedule();
    }
}

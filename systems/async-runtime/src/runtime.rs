#[allow(unused_imports)]
use crate::{BoxFuture, JoinError, JoinHandle, JoinState, Message, Task};
#[allow(unused_imports)]
use std::{
    future::Future,
    pin::Pin,
    sync::{Arc, Condvar, Mutex, mpsc},
    task::{Context, Poll, Wake, Waker},
    thread,
};

pub struct Runtime {
    sender: mpsc::Sender<Message>,
    workers: Vec<thread::JoinHandle<()>>,
}
impl Runtime {
    pub fn new(worker_count: usize) -> Self {
        let worker_count = worker_count.max(1);
        let (sender, receiver) = mpsc::channel::<Message>();
        let receiver = Arc::new(Mutex::new(receiver));
        let mut workers = Vec::with_capacity(worker_count);

        for _ in 0..worker_count {
            let receiver = receiver.clone();
            workers.push(thread::spawn(move || {
                loop {
                    let message = {
                        let receiver = receiver.lock().expect("executor receiver mutex poisoned");
                        receiver.recv()
                    };

                    match message {
                        Ok(Message::Run(task)) => task.poll(),
                        Ok(Message::Shutdown) | Err(_) => break,
                    }
                }
            }));
        }

        Self { sender, workers }
    }

    pub fn spawn<F>(&self, future: F) -> JoinHandle<F::Output>
    where
        F: Future + Send + 'static,
        F::Output: Send + 'static,
    {
        let state = Arc::new(JoinState::new());
        let task_state = state.clone();
        let wrapped = async move {
            let output = future.await;
            task_state.complete(output);
        };

        let task = Arc::new(Task {
            future: Mutex::new(Some(Box::pin(wrapped))),
            sender: self.sender.clone(),
        });
        task.schedule();

        JoinHandle { state }
    }

    pub fn block_on<F>(&self, future: F) -> F::Output
    where
        F: Future,
    {
        block_on(future)
    }
}
impl Default for Runtime {
    fn default() -> Self {
        Self::new(
            thread::available_parallelism()
                .map(usize::from)
                .unwrap_or(1),
        )
    }
}
impl Drop for Runtime {
    fn drop(&mut self) {
        for _ in &self.workers {
            let _ = self.sender.send(Message::Shutdown);
        }

        for worker in self.workers.drain(..) {
            let _ = worker.join();
        }
    }
}
pub fn spawn<F>(future: F) -> JoinHandle<F::Output>
where
    F: Future + Send + 'static,
    F::Output: Send + 'static,
{
    let state = Arc::new(JoinState::new());
    let task_state = state.clone();
    thread::spawn(move || {
        let output = block_on(future);
        task_state.complete(output);
    });

    JoinHandle { state }
}
pub fn block_on<F>(future: F) -> F::Output
where
    F: Future,
{
    struct ThreadWake(thread::Thread);

    impl Wake for ThreadWake {
        fn wake(self: Arc<Self>) {
            self.0.unpark();
        }

        fn wake_by_ref(self: &Arc<Self>) {
            self.0.unpark();
        }
    }

    let waker: Waker = Arc::new(ThreadWake(thread::current())).into();
    let mut cx = Context::from_waker(&waker);
    let mut future = std::pin::pin!(future);

    loop {
        match future.as_mut().poll(&mut cx) {
            Poll::Ready(output) => return output,
            Poll::Pending => thread::park(),
        }
    }
}

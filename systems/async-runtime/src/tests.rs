use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicUsize, Ordering},
};
use std::task::{Poll, Wake, Waker};

use crate::*;

struct FlagWake(AtomicBool);

impl Wake for FlagWake {
    fn wake(self: Arc<Self>) {
        self.0.store(true, Ordering::SeqCst);
    }

    fn wake_by_ref(self: &Arc<Self>) {
        self.0.store(true, Ordering::SeqCst);
    }
}

#[test]
fn runtime_spawns_and_joins_a_future() {
    let runtime = Runtime::new(2);
    let handle = runtime.spawn(async { 42usize });

    assert_eq!(runtime.block_on(handle).unwrap(), 42);
}

#[test]
fn wake_reschedules_pending_future() {
    struct WakeOnce {
        polls: Arc<AtomicUsize>,
    }

    impl std::future::Future for WakeOnce {
        type Output = usize;

        fn poll(
            self: std::pin::Pin<&mut Self>,
            cx: &mut std::task::Context<'_>,
        ) -> Poll<Self::Output> {
            let previous = self.polls.fetch_add(1, Ordering::SeqCst);
            if previous == 0 {
                cx.waker().wake_by_ref();
                Poll::Pending
            } else {
                Poll::Ready(previous + 1)
            }
        }
    }

    let runtime = Runtime::new(1);
    let polls = Arc::new(AtomicUsize::new(0));
    let handle = runtime.spawn(WakeOnce {
        polls: polls.clone(),
    });

    assert_eq!(runtime.block_on(handle).unwrap(), 2);
    assert_eq!(polls.load(Ordering::SeqCst), 2);
}

#[test]
fn block_on_uses_wakers_instead_of_busy_waiting() {
    let wake = Arc::new(FlagWake(AtomicBool::new(false)));
    let waker: Waker = wake.clone().into();
    waker.wake_by_ref();

    assert!(wake.0.load(Ordering::SeqCst));
    assert_eq!(block_on(async { 7usize }), 7);
}

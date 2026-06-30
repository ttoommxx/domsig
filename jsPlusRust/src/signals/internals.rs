use std::{cell::RefCell, marker::PhantomData, rc::Weak};

use async_trait::async_trait;
use web_sys::js_sys::futures::spawn_local;

use crate::signals::apis::StrongSignal;

/// This is the internal structure of a signal, it holds the the implementation details of the signal itself.
pub(crate) struct SignalInternal<R, F, _T> {
    pub(crate) callback: F,
    pub(crate) value: R,
    pub(crate) dependencies: Vec<WSignal>,
    pub(crate) is_queued: bool,
    pub(crate) _type: PhantomData<_T>,
}

impl<R, F, _T> SignalInternal<R, F, _T>
where
    R: PartialEq,
{
    /// Propagate a value: when the passed value is different from the produced value, update the signal and run dependencies.
    pub(crate) fn propagate(&mut self, value: R) {
        if value != self.value {
            self.value = value;
            self.dependencies.retain(|dep| {
                if let Some(dep) = dep.upgrade() {
                    if dep.try_queue() {
                        spawn_local(async move {
                            dep.schedule_async().await;
                        })
                    }
                    true
                } else {
                    false
                }
            });
        }
    }
}

#[async_trait(?Send)]
pub(crate) trait SignalTrait<I> {
    /// Trigger synchronous execution (if available)
    fn schedule_sync(&mut self, input: I);

    /// Trigger asynchronous execution
    async fn schedule_async(&mut self, input: I);

    /// Proxy for is_queued method
    fn queue_proxy(&mut self) -> &mut bool;
}

/// Weak signals are simply signals that hold a weak reference to SignalInternal
pub(crate) struct WeakSignal<S: ?Sized>(pub(crate) Weak<RefCell<S>>);

/// Type alias for WeakSignal with dynamic trait implementation
pub(crate) type WSignal = WeakSignal<dyn SignalTrait<()>>;

impl WSignal {
    /// Try promoting a weak signal to a string signal
    fn upgrade(&self) -> Option<DSignal> {
        self.0.upgrade().map(StrongSignal)
    }
}

/// Type alias for StrongSignal with dynamic trait implementation
type DSignal = StrongSignal<dyn SignalTrait<()>>;

impl DSignal {
    /// Try queueing the signal propagation and return true if the action has succeeded.
    fn try_queue(&self) -> bool {
        // try borrow is important because it could be currently borrowed
        if let Ok(mut _self) = self.0.try_borrow_mut() {
            let queue = _self.queue_proxy();
            if !*queue {
                *queue = true;
                return true;
            }
        }
        false
    }

    /// Schedule an asynchronous execution of the signal
    async fn schedule_async(&self) {
        let mut _self = self.0.borrow_mut();
        _self.schedule_async(()).await;
        *_self.queue_proxy() = false;
    }
}

use std::{
    cell::RefCell,
    marker::PhantomData,
    rc::{Rc, Weak},
};

use async_trait::async_trait;
use web_sys::js_sys::futures::spawn_local;

use crate::{Signal, utils::QueuedToken};

//////////////////////////////////////////////////////////// Core structure of signals

/// This is the internal structure of a signal, it holds the the implementation details of the signal itself.
pub(crate) struct SignalInternal<R, F, _T> {
    pub(crate) callback: F,
    pub(crate) result: RefCell<R>,
    pub(crate) dependencies: RefCell<Vec<WeakSignal>>,
    pub(crate) queue_token: QueuedToken,
    pub(crate) _type: PhantomData<_T>,
}

impl<R, F, _T> SignalInternal<R, F, _T>
where
    R: PartialEq,
{
    /// Update the current value and, when differnet, run dependencies.
    pub(crate) fn propagate(&self, value: R) {
        if self.update_value(value) {
            self.run_dependencies();
        }
    }

    /// Update the currently held value if new.
    ///
    /// Returns true if the value was updated.
    fn update_value(&self, value: R) -> bool {
        let mut result = self.result.borrow_mut();
        if value != *result {
            *result = value;
            true
        } else {
            false
        }
    }

    /// Runs dependencies and clear stale dependencies in the process.
    fn run_dependencies(&self) {
        self.dependencies.borrow_mut().retain(|dep| {
            if let Some(dep) = dep.upgrade() {
                dep.try_run();
                true
            } else {
                false
            }
        });
    }
}

/// This trait is implemented on Synchronous and Asynchronous signals.
#[async_trait(?Send)]
pub(crate) trait SignalTrait<I> {
    /// Trigger asynchronous execution
    async fn schedule_async(&self, input: I);

    /// Proxy for queue_token method
    fn queue_proxy(&self) -> &QueuedToken;
}

//////////////////////////////////////////////////////////// Weak signals
///
/// They are used as dependencies of other signals, so as to avoid circular dependencies.

/// Weak signals are simply signals that hold a weak reference to SignalInternal
pub(crate) struct WeakSignal(pub(crate) Weak<dyn SignalTrait<()>>);

impl WeakSignal {
    /// Try promoting a weak signal
    fn upgrade(&self) -> Option<DynamicSignal> {
        self.0.upgrade().map(DynamicSignal)
    }
}

impl<R, F, _T> Into<WeakSignal> for &Signal<R, F, _T>
where
    SignalInternal<R, F, _T>: SignalTrait<()>,
    F: 'static,
    R: 'static,
    _T: 'static,
{
    fn into(self) -> WeakSignal {
        let self_weak = Rc::downgrade(&self.0);
        let self_dyn: Weak<dyn SignalTrait<()>> = self_weak;
        WeakSignal(self_dyn)
    }
}

//////////////////////////////////////////////////////////// Dynamic signals
///
/// Weak signals can be upgraded to Dynamic signals to use their internals.
/// If successfully upgraded, the Dynamic signal can be used to propagate the signal.

/// Type alias for BaseSignal with dynamic trait implementation
pub(crate) struct DynamicSignal(pub(crate) Rc<dyn SignalTrait<()>>);

impl DynamicSignal {
    /// Try queueing the element.
    ///
    /// Returns true and the queue token if the operation is successful.
    fn try_queue(&self) -> Option<QueuedToken> {
        self.0.queue_proxy().try_queue()
    }

    /// Schedule an async run of the signal.
    async fn schedule_async(&self) {
        self.0.schedule_async(()).await;
    }

    /// Try running the signal if it's not already queued.
    fn try_run(self) {
        if let Some(queue) = self.try_queue() {
            spawn_local(async move {
                let _queue = queue;
                self.schedule_async().await;
            });
        }
    }
}

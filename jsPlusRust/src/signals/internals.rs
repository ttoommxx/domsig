use std::{
    cell::{RefCell, RefMut},
    marker::PhantomData,
    rc::Weak,
};

use async_trait::async_trait;
// use futures::lock::Mutex;
use web_sys::js_sys::futures::spawn_local;

use crate::signals::apis::BaseSignal;

//////////////////////////////////////////////////////////// Core structure of signals

/// This is the internal structure of a signal, it holds the the implementation details of the signal itself.
pub(crate) struct SignalInternal<R, F, _T> {
    pub(crate) callback: F, // THIS SHOULD BE A futures::lock::Mutex
    pub(crate) value: RefCell<R>,
    pub(crate) dependencies: RefCell<Vec<WeakSignal>>,
    pub(crate) is_queued: RefCell<bool>,
    pub(crate) _type: PhantomData<_T>,
}

impl<R, F, _T> SignalInternal<R, F, _T>
where
    R: PartialEq,
{
    /// Propagate a value: when the passed value is different from the produced value, update the signal and run dependencies.
    pub(crate) fn propagate(&self, new_value: R) {
        let mut old_value = self.value.borrow_mut();
        if new_value != *old_value {
            *old_value = new_value;
            self.dependencies.borrow_mut().retain(|dep| {
                if let Some(dep) = dep.upgrade() {
                    if dep.try_set_queue() {
                        dep.move_to_microqueue();
                    }
                    true
                } else {
                    false
                }
            });
        }
    }
}

/// This trait is implemented on Synchronous and Asynchronous signals.
#[async_trait(?Send)]
pub(crate) trait SignalTrait<I> {
    /// Trigger asynchronous execution
    async fn schedule_async(&self, input: I);

    /// Proxy for is_queued method
    fn queue_proxy(&self) -> RefMut<'_, bool>;
}

//////////////////////////////////////////////////////////// Weak signals
///
/// They are used as dependencies of other signals, so as to avoid circular dependencies.

/// Weak signals are simply signals that hold a weak reference to SignalInternal
pub(crate) struct WeakSignal(pub(crate) Weak<dyn SignalTrait<()>>);

impl WeakSignal {
    /// Try promoting a weak signal to a string signal
    fn upgrade(&self) -> Option<DynamicSignal> {
        self.0.upgrade().map(BaseSignal)
    }
}

//////////////////////////////////////////////////////////// Dynamic signals
///
/// Weak signals can be upgraded to Dynamic signals to use their internals.
/// If successfully upgraded, the Dynamic signal can be used to propagate the signal.

/// Type alias for BaseSignal with dynamic trait implementation
pub(crate) type DynamicSignal = BaseSignal<dyn SignalTrait<()>>;

impl DynamicSignal {
    /// Try setting queue to True and return true if the action has succeeded.
    fn try_set_queue(&self) -> bool {
        // try borrow is important because it could be currently borrowed
        let mut queue = self.0.queue_proxy();
        if !*queue {
            *queue = true;
            true
        } else {
            false
        }
    }

    /// Schedule an asynchronous execution of the signal
    fn move_to_microqueue(self) {
        spawn_local(async move {
            self.0.schedule_async(()).await;
            *self.0.queue_proxy() = false;
        });
    }
}

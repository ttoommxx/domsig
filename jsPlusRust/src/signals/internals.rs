use std::{
    cell::RefCell,
    marker::PhantomData,
    rc::{Rc, Weak},
};

use async_trait::async_trait;

use crate::{Signal, signals::scheduler::schedule_signal};

//////////////////////////////////////////////////////////// Core structure of signals

/// This is the internal structure of a signal, it holds the the implementation details of the signal itself.
pub(crate) struct SignalInternal<R, F, _T> {
    pub(crate) callback: F,
    pub(crate) result: RefCell<R>,
    pub(crate) dependencies: RefCell<Vec<WeakSignal>>,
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
        // todo: maybe collect the deps outside so that the self.dependencies does not stay open
        self.dependencies.borrow_mut().retain(|dep| {
            if let Some(dep) = dep.upgrade() {
                schedule_signal(dep);
                true
            } else {
                false
            }
        });
    }
}

/// This trait is implemented on Synchronous and Asynchronous signals.
#[async_trait(?Send)]
pub(crate) trait SignalTrait {
    /// Schedule execution
    fn schedule(self: Rc<Self>);
}

//////////////////////////////////////////////////////////// Weak signals
///
/// They are used as dependencies of other signals, so as to avoid circular dependencies.

/// Weak signals are simply signals that hold a weak reference to SignalInternal
pub(crate) struct WeakSignal(pub(crate) Weak<dyn SignalTrait>);

impl WeakSignal {
    /// Try promoting a weak signal
    fn upgrade(&self) -> Option<DynamicSignal> {
        self.0.upgrade().map(DynamicSignal)
    }
}

impl<R, F, _T> Into<WeakSignal> for &Signal<R, F, _T>
where
    SignalInternal<R, F, _T>: SignalTrait,
    F: 'static,
    R: 'static,
    _T: 'static,
{
    fn into(self) -> WeakSignal {
        let self_weak = Rc::downgrade(&self.0);
        let self_dyn: Weak<dyn SignalTrait> = self_weak;
        WeakSignal(self_dyn)
    }
}

//////////////////////////////////////////////////////////// Dynamic signals
///
/// Weak signals can be upgraded to Dynamic signals to use their internals.
/// If successfully upgraded, the Dynamic signal can be used to propagate the signal.

/// Dynamic trait for signal, it's the upgraded counterpart of WeakSignal
pub(crate) struct DynamicSignal(pub(crate) Rc<dyn SignalTrait>);

impl DynamicSignal {
    /// Schedule a run of the dynamic signal
    pub(crate) fn schedule(self) {
        self.0.schedule();
    }
}

impl PartialEq for DynamicSignal {
    /// Two dynamic traits are equal if they point to the same struct
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

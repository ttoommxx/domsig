use std::{
    cell::{Cell, RefCell},
    marker::PhantomData,
    rc::{Rc, Weak},
};

use crate::signals::{LocalScheduler, Signal};

//////////////////////////////////////////////////////////// Core structure of signals

/// This is the internal structure of a signal, it holds the the implementation details of the signal itself.
pub(crate) struct SignalInternal<R, F, _T> {
    pub(crate) callback: F,
    pub(crate) result: RefCell<Rc<R>>,
    pub(crate) dependencies: RefCell<Vec<WeakSignal>>,
    pub(crate) runs: Cell<usize>,
    pub(crate) _type: PhantomData<_T>,
}

impl<R, F, _T> SignalInternal<R, F, _T>
where
    R: PartialEq,
{
    /// Update the current result and, if different, run dependencies.
    pub(crate) fn propagate(&self, value: R, ctx: &LocalScheduler) {
        if self.update_result(value) {
            self.run_dependencies(ctx);
        }
    }

    /// Update the currently held value if new.
    ///
    /// Returns true if the value was updated.
    fn update_result(&self, value: R) -> bool {
        let mut result = self.result.borrow_mut();
        // NOTE: the value needs to be on the left hand side.
        // This allows user to pass new values that can escape "equality traps",
        // which are just equality methods that return always true.
        if &value != result.as_ref() {
            *result = Rc::new(value);
            true
        } else {
            false
        }
    }

    /// Clear stale dependencies and run those that can be upgraded.
    fn run_dependencies(&self, ctx: &LocalScheduler) {
        // Trim the current dependency array of those signals that have dropped.
        self.dependencies.borrow_mut().retain(|dep| {
            if let Some(dep) = dep.upgrade() {
                dep.try_queue(ctx);
                true
            } else {
                false
            }
        });
    }
}

/// This trait is implemented on Synchronous and Asynchronous signals.
///
/// It optionally returns a future if the signal is async.
pub(crate) trait SignalTrait {
    /// Execute the signal
    fn execute(self: Rc<Self>, ctx: &LocalScheduler);

    /// Try queue the signal, returns true if the queuing was successful
    /// and the signal should be pushed to the execution array.
    fn try_queue(&self) -> bool;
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
        WeakSignal(self_weak)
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
    pub(crate) fn run_callback(self, ctx: &LocalScheduler) {
        self.0.execute(ctx)
    }

    /// Try queueing the signal and return true if successful
    fn try_queue(self, ctx: &LocalScheduler) {
        if self.0.try_queue() {
            ctx.push_signal(self);
        }
    }
}

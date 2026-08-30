use std::{
    cell::RefCell,
    rc::{Rc, Weak},
};

use crate::signals::Scheduler;

//////////////////////////////////////////////////////////// Signal trait

/// This signal is sufficient for a signal to be registered as a parent signal.
pub trait SignalTrait {
    type Result;

    /// Return currently held value
    fn get(&self) -> Rc<Self::Result>;

    /// Turn the signal in a callback that adds to its dependencies
    #[doc(hidden)]
    fn to_callback_add_dependencies(&self) -> Box<dyn FnOnce(WeakSignal)>;
}

//////////////////////////////////////////////////////////// Internal structure of signals

/// This is the internal structure of a signal, it holds the the implementation details of the signal itself.
pub(crate) struct SignalInternal<R> {
    pub(crate) result: RefCell<Rc<R>>,
    pub(crate) dependencies: RefCell<Vec<WeakSignal>>,
}

impl<R> SignalInternal<R>
where
    R: PartialEq,
{
    /// Create a new element wrapper
    pub(crate) fn new(result: R) -> Self {
        SignalInternal {
            result: RefCell::new(Rc::new(result)),
            dependencies: RefCell::new(Vec::new()),
        }
    }

    /// Update the current result and, if different, run dependencies.
    pub(crate) fn propagate(&self, value: R, sched: &Scheduler) {
        if self.update_result(value) {
            self.run_dependencies(sched);
        }
    }

    /// Update the currently held value if new.
    ///
    /// Returns true if the value was updated.
    #[inline]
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
    #[inline]
    fn run_dependencies(&self, sched: &Scheduler) {
        // Trim the current dependency array of those signals that have dropped.
        self.dependencies.borrow_mut().retain(|dep| {
            if let Some(dep) = dep.upgrade() {
                dep.try_queue(sched);
                true
            } else {
                false
            }
        });
    }
}

//////////////////////////////////////////////////////////// Internal trait

/// This trait is implemented on Synchronous and Asynchronous signals.
///
/// It optionally returns a future if the signal is async.
#[doc(hidden)]
pub trait SignalPropagate {
    /// Execute the signal
    fn execute(self: Rc<Self>, sched: &Scheduler);

    /// Try queue the signal, returns true if the queuing was successful
    /// and the signal should be pushed to the execution array.
    fn try_queue(self: Rc<Self>, sched: &Scheduler);
}

/// Weak signals are simply signals that hold a weak reference to SignalInternal
///
/// They are used as dependencies of other signals, as to avoid circular dependencies.
pub(crate) type WeakSignal = Weak<dyn SignalPropagate>;

/// Dynamic trait for signal, it's the upgraded counterpart of WeakSignal
///
/// Weak signals can be upgraded to Dynamic signals to use their internals.
/// If successfully upgraded, the Dynamic signal can be used to propagate the signal.
pub(crate) type DynamicSignal = Rc<dyn SignalPropagate>;

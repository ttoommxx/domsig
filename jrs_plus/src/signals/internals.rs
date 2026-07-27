use std::{
    cell::RefCell,
    marker::PhantomData,
    rc::{Rc, Weak},
};

use crate::signals::Scheduler;

//////////////////////////////////////////////////////////// Signal

#[must_use = "Signals must be stored as values, for example via `Ctx::register_value` or `html!`, to remain active"]
pub struct Signal<I, F, R, T>(pub(crate) Rc<SignalInternal<I, F, R, T>>);

impl<I, F, R, T> Clone for Signal<I, F, R, T> {
    fn clone(&self) -> Self {
        Signal(self.0.clone())
    }
}

impl<I, F, R, T> Signal<I, F, R, T> {
    /// Get the current element
    #[inline]
    pub fn get(&self) -> Rc<R> {
        self.0.result.borrow().clone()
    }

    /// Create a new element wrapper
    pub(crate) fn new(callback: F, result: R, type_attr: T) -> Self {
        Self(Rc::new(SignalInternal {
            _input_marker: PhantomData,
            callback,
            result: RefCell::new(Rc::new(result)),
            dependencies: RefCell::new(Vec::new()),
            type_attr,
        }))
    }

    /// Turn the signal in a callback that adds to its dependencies
    #[doc(hidden)]
    #[allow(private_interfaces)]
    pub fn into_callback_add_dependencies(self) -> Box<dyn FnOnce(WeakSignal)>
    where
        F: 'static,
        I: 'static,
        R: 'static,
        T: 'static,
    {
        Box::new(move |s| self.0.dependencies.borrow_mut().push(s))
    }

    #[doc(hidden)]
    #[allow(private_interfaces, private_bounds)]
    pub fn add_parents<const N: usize>(&self, parents: [Box<dyn FnOnce(WeakSignal)>; N])
    where
        SignalInternal<I, F, R, T>: SignalTrait,
        F: 'static,
        I: 'static,
        R: 'static,
        T: 'static,
    {
        for parent in parents {
            parent(Rc::downgrade(&self.0) as WeakSignal);
        }
    }
}

//////////////////////////////////////////////////////////// Internal structure of signals

/// This is the internal structure of a signal, it holds the the implementation details of the signal itself.
pub(crate) struct SignalInternal<I, F, R, T> {
    pub(crate) _input_marker: PhantomData<I>,
    pub(crate) callback: F,
    pub(crate) result: RefCell<Rc<R>>,
    pub(crate) dependencies: RefCell<Vec<WeakSignal>>,
    pub(crate) type_attr: T,
}

impl<I, F, R, T> SignalInternal<I, F, R, T>
where
    R: PartialEq,
{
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
pub trait SignalTrait {
    /// Execute the signal
    fn execute(self: Rc<Self>, sched: &Scheduler);

    /// Try queue the signal, returns true if the queuing was successful
    /// and the signal should be pushed to the execution array.
    fn try_queue(self: Rc<Self>, sched: &Scheduler);
}

/// Weak signals are simply signals that hold a weak reference to SignalInternal
///
/// They are used as dependencies of other signals, as to avoid circular dependencies.
pub(crate) type WeakSignal = Weak<dyn SignalTrait>;

/// Dynamic trait for signal, it's the upgraded counterpart of WeakSignal
///
/// Weak signals can be upgraded to Dynamic signals to use their internals.
/// If successfully upgraded, the Dynamic signal can be used to propagate the signal.
pub(crate) type DynamicSignal = Rc<dyn SignalTrait>;

use std::{
    cell::{RefCell, RefMut},
    collections::{HashSet, VecDeque},
    rc::Rc,
};

use crate::signals::internals::DynamicSignal;

struct SchedulerState {
    pointers: RefCell<HashSet<usize>>,
    signals: RefCell<VecDeque<DynamicSignal>>, // TODO: here maybe you can use set that respect insertion order
    run_state: RefCell<()>,
}

thread_local! {
    static SCHEDULER_STATE: SchedulerState = SchedulerState::new();
}

impl SchedulerState {
    fn new() -> Self {
        Self {
            pointers: RefCell::new(HashSet::new()),
            signals: RefCell::new(VecDeque::new()),
            run_state: RefCell::new(()),
        }
    }

    /// Add signal. If there is only one, then run, otherwise don't becasue it will be running from the previous execution.
    fn add_signal(&self, signal: DynamicSignal) {
        let ptr = Rc::as_ptr(&signal.0).addr();
        if self.pointers.borrow_mut().insert(ptr) {
            self.signals.borrow_mut().push_back(signal);
        }
    }

    /// Pop a signal from the front
    fn pop_signal(&self) -> Option<DynamicSignal> {
        if let Some(signal) = self.signals.borrow_mut().pop_front() {
            let ptr = &Rc::as_ptr(&signal.0).addr();
            let was_present = self.pointers.borrow_mut().remove(ptr);
            debug_assert!(
                was_present,
                "Memory address of signal was not present in the set"
            );
            Some(signal)
        } else {
            None
        }
    }

    /// Lock the current execution to prevent increase stack size while scheduling the signals
    fn lock_run(&self) -> Result<RefMut<'_, ()>, ()> {
        // Borrow mut allows only one execution, borrow only would have always returned Ok(_)
        // We could also use a Cell, but this is more compact and provides RAII which is cleaner and safer to use.
        self.run_state.try_borrow_mut().map_err(|_| ())
    }

    /// Run all signals in the queue by popping them from the left, respecting the order.
    fn run_all(&self) {
        if let Ok(_block) = self.lock_run() {
            while let Some(signal) = self.pop_signal() {
                signal.schedule();
            }
        }
    }
}

/// Schedule a run for signal.
pub(crate) fn schedule_signal(signal: DynamicSignal) {
    SCHEDULER_STATE.with(|scheduler| {
        scheduler.add_signal(signal);
        scheduler.run_all();
    });
}

// TODO: add some test here - it is quite hard actually but might as well

use std::{
    cell::{RefCell, RefMut},
    collections::{HashSet, VecDeque},
    rc::Rc,
};

use crate::signals::DynamicSignal;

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

    /// Schedule execution of a signal on the scheduler.
    fn schedule_signal(&self, signal: DynamicSignal) {
        self.add_signal(signal);
        self.run_all();
    }

    /// Add signal. If there is only one, then run, otherwise don't becasue it will be running from the previous execution.
    fn add_signal(&self, signal: DynamicSignal) {
        let ptr = Rc::as_ptr(&signal.0).addr();
        if self.pointers.borrow_mut().insert(ptr) {
            self.signals.borrow_mut().push_back(signal);
        }
    }

    /// Create a barrier for the current execution to run only once.
    /// This prevents the stack size to increase while scheduling more signals.
    fn block_one_execution(&self) -> Result<RefMut<'_, ()>, ()> {
        // borrow_mut() allows only one execution, borrow() instead would have always returned Ok(_)
        // We could also use a Cell, but this is more compact and provides RAII which is cleaner and safer to use.
        self.run_state.try_borrow_mut().map_err(|_| ())
    }

    /// Pop a signal from the front
    fn pop_signal(&self) -> Option<DynamicSignal> {
        if let Some(signal) = self.signals.borrow_mut().pop_front() {
            let ptr = &Rc::as_ptr(&signal.0).addr();
            let present = self.pointers.borrow_mut().remove(ptr);
            debug_assert!(present, "Signal memory address not found in the hashset");
            Some(signal)
        } else {
            None
        }
    }

    /// Run all signals in the queue following a BFS algorithm (pop from the left).
    fn run_all(&self) {
        if let Ok(_barrier) = self.block_one_execution() {
            while let Some(signal) = self.pop_signal() {
                signal.execute_schedule();
            }
        }
    }
}

/// Schedule a run for signal on the global scheduler.
pub(crate) fn schedule_signal(signal: DynamicSignal) {
    SCHEDULER_STATE.with(|scheduler| scheduler.schedule_signal(signal));
}

// TODO: add some test here - it is quite hard actually but might as well

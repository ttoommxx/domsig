use std::{
    cell::{RefCell, RefMut},
    collections::{HashSet, VecDeque},
};

use crate::signals::DynamicSignal;

struct SchedulerState {
    pointers: RefCell<HashSet<*const ()>>, // pointers to the data held by Rc
    signals: RefCell<VecDeque<DynamicSignal>>,
    run_state: RefCell<()>,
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
    fn push_signals(&self, signals: Vec<DynamicSignal>) {
        for signal in signals {
            if self.pointers.borrow_mut().insert(signal.ptr()) {
                self.signals.borrow_mut().push_back(signal);
            }
        }
    }

    /// Create a barrier for the current schedule execution to run only once.
    /// This prevents the stack size to increase while signals schedule more signals.
    fn block_one_execution(&self) -> Result<RefMut<'_, ()>, ()> {
        // borrow_mut() permits only one borrow at the time.
        // We could also use a Cell and set true and false at need,
        // but this is more compact and provides RAII which is cleaner and safer to use.
        self.run_state.try_borrow_mut().map_err(|_| ())
    }

    /// Pop a signal from the front
    fn pop_signal(&self) -> Option<DynamicSignal> {
        if let Some(signal) = self.signals.borrow_mut().pop_front() {
            let ptr_exists = self.pointers.borrow_mut().remove(&signal.ptr());
            debug_assert!(ptr_exists, "Signal pointer not found in the hashset");
            Some(signal)
        } else {
            None
        }
    }

    /// Run all signals in the queue following a BFS algorithm (pop from the left).
    fn run(&self) {
        if let Ok(_barrier) = self.block_one_execution() {
            while let Some(signal) = self.pop_signal() {
                signal.execute_schedule();
            }
        }
    }
}

thread_local! {
    static SCHEDULER_STATE: SchedulerState = SchedulerState::new();
}

/// Schedule a run for signal on the global scheduler.
pub(crate) fn schedule_signals(signals: Vec<DynamicSignal>) {
    SCHEDULER_STATE.with(|scheduler| {
        scheduler.push_signals(signals);
        scheduler.run();
    });
}

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, rc::Rc};

    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

    use crate::signals::signal;

    wasm_bindgen_test_configure!(run_in_browser);

    #[wasm_bindgen_test]
    fn batch_jobs() {
        let s1 = signal!(0_i32 => |i| i+1);
        let _s1 = s1.clone();
        let s2_1 = signal!(|i| i + 1, _s1);
        let _s1 = s1.clone();
        let s2_2 = signal!(|i| i + 1, _s1);
        let n_execution = Rc::new(RefCell::new(0));
        let _n_execution = n_execution.clone();
        let _s3 = signal!(
            |_i, _j| {
                *_n_execution.borrow_mut() += 1;
            },
            s2_1,
            s2_2
        );
        // initially it has run only once.
        assert_eq!(*n_execution.borrow(), 1);

        s1.run(1);
        assert_eq!(*n_execution.borrow(), 2);

        s1.run(2);
        assert_eq!(*n_execution.borrow(), 3);
    }
}

use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
};

use crate::signals::DynamicSignal;

thread_local! {
    /// Global state that collects the graph that is being executed.
    static SCHEDULER_STATE: SchedulerState = SchedulerState::new();
}

pub(crate) struct SchedulerState {
    signals: RefCell<VecDeque<DynamicSignal>>,
    is_running: Cell<bool>,
}

impl SchedulerState {
    fn new() -> Self {
        Self {
            signals: RefCell::new(VecDeque::new()),
            is_running: Cell::new(false),
        }
    }

    /// Add signals and run the scheduler
    pub(crate) fn execute(signals: Vec<DynamicSignal>) {
        SCHEDULER_STATE.with(|scheduler| {
            scheduler.push_signals(signals);
            scheduler.run_all();
        })
    }

    /// Add signals to the queue
    fn push_signals(&self, signals: Vec<DynamicSignal>) {
        self.signals.borrow_mut().extend(signals);
    }

    /// Pop a signal from the front
    fn pop_signal(&self) -> Option<DynamicSignal> {
        self.signals.borrow_mut().pop_front()
    }

    /// Run all signals in the queue following a BFS algorithm (pop from the left).
    pub(crate) fn run_all(&self) {
        if self.is_running.get() {
            return;
        }
        self.is_running.set(true);
        while let Some(signal) = self.pop_signal() {
            signal.execute_schedule();
        }
        self.is_running.set(false);
    }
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

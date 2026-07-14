use std::{
    cell::{Cell, RefCell},
    collections::{HashSet, VecDeque},
};

use futures::stream::{FuturesUnordered, StreamExt};
use web_sys::js_sys::futures::spawn_local;

use crate::signals::DynamicSignal;

thread_local! {
    /// Global state that collects the graph that is being executed.
    static SCHEDULER_STATE: SchedulerState = SchedulerState::new();
}

pub struct SchedulerState {
    // pointers to the data held by Rc - using default hashser I can use HashSet::with_hasher
    // which is a const function and so can be used in the global scope
    pointers: RefCell<HashSet<*const ()>>,

    signals: RefCell<VecDeque<DynamicSignal>>,
    is_running: Cell<bool>,
}

impl SchedulerState {
    fn new() -> Self {
        Self {
            pointers: RefCell::new(HashSet::new()),
            signals: RefCell::new(VecDeque::new()),
            is_running: Cell::new(false),
        }
    }

    /// Add and run signals from the queue
    pub fn schedule_signals(signals: Vec<DynamicSignal>) {
        SCHEDULER_STATE.with(|scheduler| {
            scheduler.push_signals(signals);
            scheduler.run_all();
        })
    }

    //////////////////////////////////////////////////////////// Synchronous signals

    /// Add multiple signals to the queue
    fn push_signals(&self, signals: Vec<DynamicSignal>) {
        let mut pointers = self.pointers.borrow_mut();
        let mut current_signals = self.signals.borrow_mut();

        for signal in signals {
            if pointers.insert(signal.ptr()) {
                current_signals.push_back(signal);
            }
        }
    }

    /// Pop a signal from the front
    fn pop_signal(&self) -> Option<DynamicSignal> {
        let signal = self.signals.borrow_mut().pop_front()?;
        let ptr_exists = self.pointers.borrow_mut().remove(&signal.ptr());
        debug_assert!(ptr_exists, "Signal pointer not found in the set.");
        Some(signal)
    }

    /// Run all signals in the queue following a BFS algorithm (pop from the left).
    fn run_all(&self) {
        if self.is_running.get() {
            return;
        }
        self.is_running.set(true);

        // execute all signals and collect the futures to be run on the next tick
        let mut async_signals = FuturesUnordered::new();
        while let Some(signal) = self.pop_signal() {
            if let Some(future) = signal.execute_schedule() {
                async_signals.push(future);
            };
        }
        if !async_signals.is_empty() {
            spawn_local(async move { while async_signals.next().await.is_some() {} });
        }

        debug_assert!(
            self.pointers.borrow().is_empty(),
            "The set of pointers is not empty when the signal execution has finished."
        );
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

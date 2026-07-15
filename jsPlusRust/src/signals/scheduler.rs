use std::{cell::RefCell, collections::VecDeque};

use crate::signals::DynamicSignal;

pub(crate) struct LocalScheduler {
    queue: RefCell<VecDeque<DynamicSignal>>,
}

impl LocalScheduler {
    fn new() -> Self {
        Self {
            queue: RefCell::new(VecDeque::new()),
        }
    }

    /// Add signals to the queue
    #[inline(always)]
    pub(crate) fn push_signal(&self, signal: DynamicSignal) {
        self.queue.borrow_mut().push_back(signal);
    }

    /// Pop a signal from the front
    #[inline(always)]
    fn pop_signal(&self) -> Option<DynamicSignal> {
        self.queue.borrow_mut().pop_front()
    }

    /// Entry point for using a signal scheduler.
    ///
    /// Initialize a scheduler via a callback that accepts itself as the context.
    /// This callback is is passed around and used to register signals.
    /// When the callback has finished, trigger a run.
    pub(crate) fn run_with<F: FnOnce(&Self)>(init_fun: F) {
        let ctx = Self::new();
        init_fun(&ctx);
        while let Some(signal) = ctx.pop_signal() {
            signal.run_callback(&ctx);
        }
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

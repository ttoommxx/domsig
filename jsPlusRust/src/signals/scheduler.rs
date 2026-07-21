use std::{cell::RefCell, collections::VecDeque};

use crate::signals::DynamicSignal;

//////////////////////////////////////////////////////////// Scheduler

pub struct Scheduler {
    queue: RefCell<VecDeque<DynamicSignal>>,
}

impl Scheduler {
    /// Entry point for using a signal scheduler.
    ///
    /// Initialize a scheduler via a callback that accepts itself as the context.
    /// This callback is is passed around and used to register signals.
    /// When the callback has finished, trigger a run of all signals.
    ///
    /// This function accepts both synchronous and asynchronous callbacks:
    pub fn run<F>(context_fun: F)
    where
        F: FnOnce(&Scheduler),
    {
        let sched = &Scheduler::new();
        context_fun(sched);
        sched.run_all_signals();
    }

    /// Entry point (async) for using a signal scheduler.
    ///
    /// Initialize a scheduler via a callback that accepts itself as the context.
    /// This callback is is passed around and used to register signals.
    /// When the callback has finished, trigger a run of all signals.
    ///
    /// This function accepts both synchronous and asynchronous callbacks:
    pub async fn async_run<F>(context_fun: F)
    where
        F: AsyncFnOnce(&Scheduler),
    {
        let sched = &Scheduler::new();
        context_fun(sched).await;
        sched.run_all_signals();
    }

    fn new() -> Self {
        Self {
            queue: RefCell::new(VecDeque::new()),
        }
    }

    /// Add signals to the queue
    #[inline]
    pub(crate) fn push_signal(&self, signal: DynamicSignal) {
        self.queue.borrow_mut().push_back(signal);
    }

    /// Pop a signal from the front
    #[inline]
    fn pop_signal(&self) -> Option<DynamicSignal> {
        self.queue.borrow_mut().pop_front()
    }

    /// Run all signals that have been currently queued.
    #[inline]
    fn run_all_signals(&self) {
        while let Some(signal) = self.pop_signal() {
            signal.execute(self);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, ops::AddAssign, rc::Rc};

    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

    use crate::signals::{Scheduler, async_signal, signal};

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
        let _s3 = signal!(|_i, _j| _n_execution.borrow_mut().add_assign(1), s2_1, s2_2);
        // initially it has run only once.
        assert_eq!(*n_execution.borrow(), 1);

        Scheduler::run(|sched| s1.run(1, sched));
        assert_eq!(*n_execution.borrow(), 2);

        Scheduler::run(|sched| s1.run(2, sched));
        assert_eq!(*n_execution.borrow(), 3);
    }

    #[wasm_bindgen_test]
    async fn schedule_together() {
        let r1 = signal!(0_isize => |i| i-1);
        let r2 = signal!(0_isize => |i| i+1);
        let _r1 = r1.clone();
        let _r2 = r2.clone();
        let count = Rc::new(RefCell::new(0));
        let _count = count.clone();

        let _r3 = signal!(|_, _| _count.borrow_mut().add_assign(1), _r1, _r2);
        assert_eq!(*count.borrow(), 1);

        // calling each individual signals triggers one re-run
        Scheduler::run(|sched| r1.run(10, sched));
        Scheduler::run(|sched| r2.run(-21, sched));
        assert_eq!(*count.borrow(), 3);

        // calling them together triggers 1 re-run
        Scheduler::run(|sched| {
            r1.run(100, sched);
            r2.run(-211, sched);
        });

        assert_eq!(*count.borrow(), 4);
    }

    #[wasm_bindgen_test]
    async fn schedule_together_async() {
        let r1 = async_signal!(0_isize => async |i| i-1).await;
        let r2 = async_signal!(0_isize => async |i| i+1).await;
        let _r1 = r1.clone();
        let _r2 = r2.clone();
        let count = Rc::new(RefCell::new(0));
        let _count = count.clone();

        let _r3 = signal!(|_, _| _count.borrow_mut().add_assign(1), _r1, _r2);
        assert_eq!(*count.borrow(), 1);

        // calling each individual signals triggers one re-run
        Scheduler::async_run(async |sched| r1.run(10, sched).await).await;
        Scheduler::async_run(async |sched| r2.run(-21, sched).await).await;
        assert_eq!(*count.borrow(), 3);

        // calling them together triggers 1 re-run
        Scheduler::async_run(async |sched| {
            futures::join!(r1.run(100, sched), r2.run(-211, sched));
        })
        .await;

        assert_eq!(*count.borrow(), 4);
    }
}

use std::{
    cell::RefCell,
    collections::{HashSet, VecDeque},
    rc::Rc,
};

use crate::signals::DynamicSignal;

pub struct Scheduler(RefCell<_Scheduler>);

type SignalId = *const (); // Signals are AlWAYS behind Rs, so we point at the data to get the ID

struct _Scheduler {
    queue: VecDeque<DynamicSignal>,
    ids_queue: HashSet<SignalId>,
}

impl Scheduler {
    /// Entry point for using a signal scheduler.
    ///
    /// Initialize a scheduler via a callback that accepts itself as the context.
    /// This callback is is passed around and used to register signals.
    /// When the callback has finished, trigger a run of all signals.
    ///
    /// This function accepts both synchronous and asynchronous callbacks.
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
    /// This function accepts both synchronous and asynchronous callbacks.
    pub async fn async_run<F>(context_fun: F)
    where
        F: AsyncFnOnce(&Scheduler),
    {
        let sched = &Scheduler::new();
        context_fun(sched).await;
        sched.run_all_signals();
    }

    fn new() -> Self {
        Self(RefCell::new(_Scheduler {
            queue: VecDeque::new(),
            ids_queue: HashSet::new(),
        }))
    }

    /// Add signals to the queue
    pub(crate) fn push_signal(&self, signal: DynamicSignal) {
        let id = Rc::as_ptr(&signal) as SignalId;
        let mut internal = self.0.borrow_mut();
        if internal.ids_queue.insert(id) {
            internal.queue.push_back(signal);
        }
        debug_assert!(internal.ids_queue.len() == internal.queue.len());
    }

    /// Pop a signal from the front
    #[inline]
    fn pop_signal(&self) -> Option<DynamicSignal> {
        let mut internal = self.0.borrow_mut();
        let signal = internal.queue.pop_front()?;
        let id = Rc::as_ptr(&signal) as SignalId;
        internal.ids_queue.remove(&id);
        debug_assert!(internal.ids_queue.len() == internal.queue.len());
        Some(signal)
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
        let s2_1 = signal!(|i| i + 1, s1);
        let s2_2 = signal!(|i| i + 1, s1);
        let n_execution = Rc::new(RefCell::new(0));
        let _n_execution = n_execution.clone();
        let _s3 = signal!(|_i, _j| _n_execution.borrow_mut().add_assign(1), s2_1, s2_2);
        // initially it has run only once.
        assert_eq!(*n_execution.borrow(), 1);

        s1.run(1);
        assert_eq!(*n_execution.borrow(), 2);

        s1.run(2);
        assert_eq!(*n_execution.borrow(), 3);
    }

    #[wasm_bindgen_test]
    async fn schedule_together() {
        let r1 = signal!(0_isize => |i| i-1);
        let r2 = signal!(0_isize => |i| i+1);
        let count = Rc::new(RefCell::new(0));
        let _count = count.clone();

        let _r3 = signal!(|_, _| _count.borrow_mut().add_assign(1), r1, r2);
        assert_eq!(*count.borrow(), 1);

        // calling each individual signals triggers one re-run
        r1.run(10);
        r2.run(-21);
        assert_eq!(*count.borrow(), 3);

        // calling them together triggers 1 re-run
        Scheduler::run(|sched| {
            r1.schedule(100, sched);
            r2.schedule(-211, sched);
        });

        assert_eq!(*count.borrow(), 4);
    }

    #[wasm_bindgen_test]
    async fn schedule_together_async() {
        let r1 = async_signal!(0_isize => async |i| i-1).await;
        let r2 = async_signal!(0_isize => async |i| i+1).await;
        let count = Rc::new(RefCell::new(0));
        let _count = count.clone();

        let _r3 = signal!(|_, _| _count.borrow_mut().add_assign(1), r1, r2);
        assert_eq!(*count.borrow(), 1);

        // calling each individual signals triggers one re-run
        r1.run(10).await;
        r2.run(-21).await;
        assert_eq!(*count.borrow(), 3);

        // calling them together triggers 1 re-run
        Scheduler::async_run(async |sched| {
            futures::join!(r1.schedule(100, sched), r2.schedule(-211, sched));
        })
        .await;

        assert_eq!(*count.borrow(), 4);
    }
}

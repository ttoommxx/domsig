use std::{cell::RefCell, collections::VecDeque, pin::Pin};

use crate::signals::DynamicSignal;

//////////////////////////////////////////////////////////// Infer sync and async
///
/// This trait implementation is used to infer FnOnce() or AsyncFnOnce() and return the correct type:
/// empty for FnOnce() and a task for AsyncFnOnce()

trait InferFunction<R> {
    fn run(self) -> R;
}

impl<F> InferFunction<()> for F
where
    F: FnOnce(&Scheduler) -> (),
{
    fn run(self) -> () {
        let sched = &Scheduler::new();
        self(sched);
        sched.run_all_signals();
    }
}

type Task<'a> = Pin<Box<dyn Future<Output = ()> + 'a>>;

impl<'a, F> InferFunction<Task<'a>> for F
where
    F: AsyncFnOnce(&Scheduler) -> () + 'a,
{
    fn run(self) -> Task<'a> {
        Box::pin(async move {
            let sched = &Scheduler::new();
            self(sched).await;
            sched.run_all_signals();
        })
    }
}

//////////////////////////////////////////////////////////// Scheduler

pub struct Scheduler {
    queue: RefCell<VecDeque<DynamicSignal>>,
}

impl Scheduler {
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

    /// Entry point for using a signal scheduler.
    ///
    /// Initialize a scheduler via a callback that accepts itself as the context.
    /// This callback is is passed around and used to register signals.
    /// When the callback has finished, trigger a run of all signals.
    ///
    /// This function accepts both synchronous and asynchronous callbacks:
    #[allow(private_bounds)]
    pub fn run<F, O>(context_fun: F) -> O
    where
        F: InferFunction<O>,
    {
        InferFunction::run(context_fun)
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, ops::AddAssign, rc::Rc};

    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

    use crate::signals::{Scheduler, signal};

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

        Scheduler::run(|sched: &Scheduler| s1.run(1, sched));
        assert_eq!(*n_execution.borrow(), 2);

        Scheduler::run(|sched: &Scheduler| s1.run(2, sched));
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
        Scheduler::run(|sched: &Scheduler| r1.run(10, sched));
        Scheduler::run(|sched: &Scheduler| r2.run(-21, sched));
        assert_eq!(*count.borrow(), 3);

        // calling them together triggers 1 re-run
        Scheduler::run(|sched: &Scheduler| {
            r1.run(100, sched);
            r2.run(-211, sched);
        });

        assert_eq!(*count.borrow(), 4);
    }

    #[wasm_bindgen_test]
    async fn schedule_together_async() {
        let r1 = signal!(@async 0_isize => async |i| i-1).await;
        let r2 = signal!(@async 0_isize => async |i| i+1).await;
        let _r1 = r1.clone();
        let _r2 = r2.clone();
        let count = Rc::new(RefCell::new(0));
        let _count = count.clone();

        let _r3 = signal!(|_, _| _count.borrow_mut().add_assign(1), _r1, _r2);
        assert_eq!(*count.borrow(), 1);

        // calling each individual signals triggers one re-run
        Scheduler::run(async |sched: &Scheduler| r1.run(10, sched).await).await;
        Scheduler::run(async |sched: &Scheduler| r2.run(-21, sched).await).await;
        assert_eq!(*count.borrow(), 3);

        // calling them together triggers 1 re-run
        Scheduler::run(async |sched: &Scheduler| {
            futures::join!(r1.run(100, sched), r2.run(-211, sched));
        })
        .await;

        assert_eq!(*count.borrow(), 4);
    }
}

use std::{cell::Cell, marker::PhantomData, rc::Rc};

use web_sys::js_sys::futures::spawn_local;

use crate::signals::{Scheduler, Signal, SignalInternal, SignalTrait};

//////////////////////////////////////////////////////////// Async signal type

pub(crate) struct AsyncSignal<T> {
    is_queued: Cell<bool>,
    runs: Cell<u32>,
    _market: PhantomData<T>,
}

impl<T> AsyncSignal<T> {
    fn new() -> Self {
        Self {
            is_queued: Cell::new(false),
            runs: Cell::new(0),
            _market: PhantomData,
        }
    }
}

//////////////////////////////////////////////////////////// Internal structure implementation

impl<R, F> SignalTrait for SignalInternal<R, F, AsyncSignal<()>>
where
    F: AsyncFn(()) -> R + 'static,
    R: PartialEq + 'static,
{
    fn execute(self: Rc<Self>, _sched: &Scheduler) {
        self.type_attr.is_queued.set(false);
        // this is safe to wrap, as there cannot be more than 2**32 many downloads at once
        let run_number = self.type_attr.runs.get().wrapping_add(1);
        self.type_attr.runs.set(run_number);
        spawn_local(async move {
            // in async, we always run new callbacks and only keep the result if it was the latest
            let res = (self.callback)(()).await;
            if self.type_attr.runs.get() == run_number {
                Scheduler::run(|sched| self.propagate(res, sched));
            }
        });
    }

    fn try_queue(self: Rc<Self>, sched: &Scheduler) {
        if !self.type_attr.is_queued.get() {
            self.type_attr.is_queued.set(true);
            sched.push_signal(self);
        }
    }
}

//////////////////////////////////////////////////////////// Signal type APIs

/// Implementation for root signals
impl<R, F, I> Signal<R, F, AsyncSignal<I>>
where
    F: AsyncFn(I) -> R,
    R: PartialEq,
{
    /// Run the signal with the current inputs
    pub async fn run(&self, input: I, sched: &Scheduler) {
        let res = (self.0.callback)(input).await;
        self.0.propagate(res, sched);
    }

    /// Create a new async signals
    pub(crate) async fn async_new(callback: F, input: I) -> Self {
        let value = callback(input).await;
        Self::new(callback, value, AsyncSignal::new())
    }
}

/// Implementation for derived signals
impl<R, F> Signal<R, F, AsyncSignal<()>>
where
    F: AsyncFn(()) -> R,
    R: PartialEq,
{
    /// Trigger the signal
    pub async fn trigger(&self, sched: &Scheduler) {
        self.run((), sched).await;
    }
}

//////////////////////////////////////////////////////////// Tests

#[cfg(test)]
mod tests {
    use futures::join;
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

    use crate::{
        signals::{Scheduler, signal},
        utils::tests::yield_ev,
    };

    wasm_bindgen_test_configure!(run_in_browser);

    #[wasm_bindgen_test]
    async fn one_async() {
        let resource = signal!(@async async || {
            yield_ev(2).await;
            5
        })
        .await;
        let signal = signal!(|t: &u32| t + 1, resource);

        assert_eq!(*signal.get(), 6);
    }

    #[wasm_bindgen_test]
    async fn two_async() {
        let (r1, r2) = join!(
            signal!(@async async || {
                yield_ev(2).await;
                5
            }),
            signal!(@async async || {
                yield_ev(1).await;
                3
            })
        );
        let signal = signal!(|t1: &u32, t2: &u32| t1 + t2, r1, r2);

        assert_eq!(*signal.get(), 8);
    }

    #[wasm_bindgen_test]
    async fn diamond_shape() {
        let r1 = signal!(@async 0_u32 => async |v| v + 1).await;
        let _r1 = r1.clone();
        let r2 = signal!(@async async |b: &u32| b+1, _r1).await;
        let r3 = signal!(@async async |b: &u32| format!("{}", b+3), r1).await;
        let r4 = signal!(@async async |c: &u32, d: &str| format!("{} {}",c,d), r2, r3).await;

        assert_eq!(*r4.get(), "2 4");
    }

    #[wasm_bindgen_test]
    async fn retrigger() {
        let r1 = signal!(@async 0_u32 => async |v| v + 1).await;
        let _r1 = r1.clone();
        let r2 = signal!(@async async |t: &u32| t*2, _r1).await;

        assert_eq!(*r2.get(), 2);

        Scheduler::run_async(async |sched| r1.run(2, sched).await).await;
        // need to wait, we push new signal callbacks on the micro queue
        yield_ev(1).await;
        assert_eq!(*r2.get(), 6);
    }

    #[wasm_bindgen_test]
    async fn latest_wins() {
        let r1 = signal!(0_usize => |i| i);
        let _r1 = r1.clone();
        let r2 = signal!(@async async |&i| {
            yield_ev(i).await;
            i
        }, _r1)
        .await;

        Scheduler::run(|sched| r1.run(3, sched));

        yield_ev(10).await;

        // 3 should win the race and 5 will never be set
        assert_eq!(*r2.get(), 3);
    }
}

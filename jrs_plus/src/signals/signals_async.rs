use std::{cell::Cell, marker::PhantomData, rc::Rc};

use web_sys::js_sys::futures::spawn_local;

use crate::signals::{Scheduler, SignalInternal, SignalPropagate, SignalTrait, WeakSignal};

//////////////////////////////////////////////////////////// Async signal type attributes

#[must_use = "Async Signals must be stored as values to remain active, for example pass them to `html!`."]
pub struct AsyncSignal<I, F, R>(pub(crate) Rc<_AsyncSignal<I, F, R>>);

impl<I, F, R> Clone for AsyncSignal<I, F, R> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

pub(crate) struct _AsyncSignal<I, F, R> {
    is_queued: Cell<bool>,
    runs: Cell<u32>,
    _input_marker: PhantomData<I>,
    callback: F,
    internal: SignalInternal<R>,
}

impl<F, R> SignalPropagate for _AsyncSignal<(), F, R>
where
    F: AsyncFn(()) -> R + 'static,
    R: PartialEq + 'static,
{
    fn execute(self: Rc<Self>, _sched: &Scheduler) {
        self.is_queued.set(false);
        // this is safe to wrap, as there cannot be more than 2**32 many downloads at once
        let run_number = self.runs.get().wrapping_add(1);
        self.runs.set(run_number);

        spawn_local(async move {
            // in async, we always run new callbacks and only keep the result when it's the latest
            let res = (self.callback)(()).await;
            if self.runs.get() == run_number {
                Scheduler::run(|sched| self.internal.propagate(res, sched));
            }
        });
    }

    fn try_queue(self: Rc<Self>, sched: &Scheduler) {
        if !self.is_queued.get() {
            self.is_queued.set(true);
            sched.push_signal(self);
        }
    }
}

impl<I, F, R> SignalTrait for AsyncSignal<I, F, R>
where
    I: 'static,
    F: AsyncFn(I) -> R + 'static,
    R: 'static,
{
    type Result = R;

    #[inline]
    fn get(&self) -> Rc<R> {
        self.0.internal.result.borrow().clone()
    }

    #[doc(hidden)]
    fn to_callback_add_dependencies(&self) -> Box<dyn FnOnce(WeakSignal)> {
        let this_signal = self.clone().to_owned();
        Box::new(move |s| this_signal.0.internal.dependencies.borrow_mut().push(s))
    }
}

//////////////////////////////////////////////////////////// Signal type APIs

/// Implementation for root signals
impl<I, F, R> AsyncSignal<I, F, R>
where
    F: AsyncFn(I) -> R + 'static,
    R: PartialEq + 'static,
    I: Sized + 'static,
{
    pub async fn new(callback: F, init: I) -> Self {
        let result = callback(init).await;
        Self(Rc::new(_AsyncSignal {
            is_queued: Cell::new(false),
            runs: Cell::new(0),
            _input_marker: PhantomData,
            callback,
            internal: SignalInternal::new(result),
        }))
    }

    /// Run the signal with the current inputs concurrenctly with other signals
    pub async fn schedule(&self, input: I, sched: &Scheduler) {
        let res = (self.0.callback)(input).await;
        self.0.internal.propagate(res, sched);
    }

    /// Run the signal with the current inputs
    pub async fn run(&self, input: I) {
        Scheduler::async_run(async |sched| self.schedule(input, sched).await).await
    }
}

/// Implementation for derived signals
impl<F, R> AsyncSignal<(), F, R>
where
    F: AsyncFn(()) -> R + 'static,
    R: PartialEq + 'static,
{
    /// Trigger the signal concurrenctly with other signals
    pub async fn schedule_trigger(&self, sched: &Scheduler) {
        self.schedule((), sched).await;
    }

    /// Trigger the signal
    pub async fn trigger(&self) {
        self.run(()).await
    }

    #[doc(hidden)]
    pub fn add_parents<const N: usize>(&self, parents: [Box<dyn FnOnce(WeakSignal)>; N]) {
        for parent in parents {
            parent(Rc::downgrade(&self.0) as WeakSignal);
        }
    }
}

//////////////////////////////////////////////////////////// Macro

/// Create a new async signal. Each signal starts with
/// - {function}, {signal1}, {signal2}, ... (derived signals)
/// - {initial value} => {function} (root signals)
///
/// The function should accept one argument per parent signal, whose type (which has to be specified),
/// is a reference to the type. For example
///
/// # Examples
///
/// ```
/// async {
///     let signal_1 = async_signal!(async || 1_u32).await;
///     let signal_2 = async_signal!("tommaso_n" => async |s| s.to_string()).await;
///     let signal_3 = async_signal!(
///         async |n: &u32, name: &str| format!("{name}_{n}"), signal_1, signal_2
///     );
/// }
/// ```
///
/// Sync and async signals can be combined at will.
///
/// Signals are very aggressively dropped by the compiler as they are 'static, so it is always recommended to
/// tie them to the lifetime of another object if they don't have children.
/// The framework takes care of this when using them within `html!`,
/// otherwise it is recommended to use `Ctx::register_value`.
#[doc(hidden)]
#[macro_export]
macro_rules! __async_signal {
    ($input:expr => $callback:expr) => {
        $crate::signals::AsyncSignal::new($callback, $input)
    };

    ($callback:expr $(, $sig:ident)*) => { async {
        #[allow(unused_imports)]
        use $crate::signals::{AsyncSignal, SignalTrait};

        $( let $sig = ::std::clone::Clone::clone(&$sig); )*
        let parents = [ $( SignalTrait::to_callback_add_dependencies(&$sig) ,)* ];

        let callback = async move |_: ()| ($callback)( $( SignalTrait::get(&$sig).as_ref(), )* ).await;
        let signal = AsyncSignal::new(callback, ()).await;

        AsyncSignal::add_parents(&signal, parents);

        signal
    }};
}

pub use __async_signal as async_signal;

//////////////////////////////////////////////////////////// Tests

#[cfg(test)]
mod tests {
    use futures::join;
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

    use crate::{
        signals::{SignalTrait, async_signal, signal},
        utils::tests::yield_ev,
    };

    wasm_bindgen_test_configure!(run_in_browser);

    #[wasm_bindgen_test]
    async fn one_async() {
        let resource = async_signal!(async || {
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
            async_signal!(async || {
                yield_ev(2).await;
                5
            }),
            async_signal!(async || {
                yield_ev(1).await;
                3
            })
        );
        let signal = signal!(|t1: &u32, t2: &u32| t1 + t2, r1, r2);

        assert_eq!(*signal.get(), 8);
    }

    #[wasm_bindgen_test]
    async fn diamond_shape() {
        let r1 = async_signal!( 0_u32 => async |v| v + 1).await;
        let r2 = async_signal!(async |b: &u32| b + 1, r1).await;
        let r3 = async_signal!(async |b: &u32| format!("{}", b + 3), r1).await;
        let r4 = async_signal!(async |c: &u32, d: &str| format!("{} {}", c, d), r2, r3).await;

        assert_eq!(*r4.get(), "2 4");
    }

    #[wasm_bindgen_test]
    async fn retrigger() {
        let r1 = async_signal!( 0_u32 => async |v| v + 1).await;
        let r2 = async_signal!(async |t: &u32| t * 2, r1).await;

        assert_eq!(*r2.get(), 2);

        r1.run(2).await;
        // need to wait, we push new signal callbacks on the micro queue
        yield_ev(1).await;
        assert_eq!(*r2.get(), 6);
    }

    #[wasm_bindgen_test]
    async fn latest_wins() {
        let r1 = signal!(0_usize => |i| i);
        let r2 = async_signal!(
            async |&i| {
                yield_ev(i).await;
                i
            },
            r1
        )
        .await;

        r1.run(3);

        yield_ev(10).await;

        // 3 should win the race and 5 will never be set
        assert_eq!(*r2.get(), 3);
    }
}

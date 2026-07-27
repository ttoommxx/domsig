use std::{cell::Cell, rc::Rc};

use web_sys::js_sys::futures::spawn_local;

use crate::signals::{Scheduler, Signal, SignalInternal, SignalTrait};

//////////////////////////////////////////////////////////// Async signal type attributes

pub struct TypeAsyncSignal {
    is_queued: Cell<bool>,
    runs: Cell<u32>,
}

impl TypeAsyncSignal {
    fn new() -> Self {
        Self {
            is_queued: Cell::new(false),
            runs: Cell::new(0),
        }
    }
}

//////////////////////////////////////////////////////////// Internal structure implementation

impl<F, R> SignalTrait for SignalInternal<(), F, R, TypeAsyncSignal>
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
            // in async, we always run new callbacks and only keep the result when it's the latest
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
impl<I, F, R> Signal<I, F, R, TypeAsyncSignal>
where
    F: AsyncFn(I) -> R,
    R: PartialEq,
    I: Sized,
{
    /// Run the signal with the current inputs concurrenctly with other signals
    pub async fn schedule(&self, input: I, sched: &Scheduler) {
        let res = (self.0.callback)(input).await;
        self.0.propagate(res, sched);
    }

    /// Run the signal with the current inputs
    pub async fn run(&self, input: I) {
        Scheduler::async_run(async |sched| self.schedule(input, sched).await).await
    }

    /// Create a new async signals
    pub(crate) async fn async_new(callback: F, input: I) -> Self {
        let value = callback(input).await;
        Self::new(callback, value, TypeAsyncSignal::new())
    }
}

/// Implementation for derived signals
impl<F, R> Signal<(), F, R, TypeAsyncSignal>
where
    F: AsyncFn(()) -> R,
    R: PartialEq,
{
    /// Trigger the signal concurrenctly with other signals
    pub async fn schedule_trigger(&self, sched: &Scheduler) {
        self.schedule((), sched).await;
    }

    /// Trigger the signal
    pub async fn trigger(&self) {
        self.run(()).await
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
        $crate::signals::Signal::async_new($callback, $input)
    };

    ($callback:expr $(, $sig:ident)*) => { async {
        use $crate::signals::Signal;

        $( let $sig = $sig.clone(); )*
        let parents = [ $( $sig.clone().into_callback_add_dependencies() ,)* ];

        let callback = async move |_: ()| ($callback)( $( &*$sig.get(), )* ).await;
        let signal = Signal::async_new(callback, ()).await;

        signal.add_parents(parents);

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
        signals::{async_signal, signal},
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

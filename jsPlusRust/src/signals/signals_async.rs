use async_trait::async_trait;
use web_sys::js_sys::futures::spawn_local;

use crate::__signal_propagate;
use crate::signals::{_RootSignalAsync, _SignalAsync, Signal, SignalInteral, SignalTrait};

//////////////////////////////////////////////////////////// Trait implementation

#[async_trait(?Send)]
impl<R, F> SignalTrait for SignalInteral<R, F, _SignalAsync>
where
    F: AsyncFn() -> R,
    R: PartialEq,
{
    fn run(&mut self) {}

    /// This function is not safe for concurrency so always trigger via "run" from Signal initially
    async fn run_async(&mut self) {
        let res = (self.callback)().await;
        __signal_propagate!(self, res);
    }

    fn is_queued(&self) -> bool {
        self.is_queued
    }

    fn set_queue(&mut self, value: bool) {
        self.is_queued = value;
    }
}

//////////////////////////////////////////////////////////// APIs

impl<R, F> Signal<R, F, _SignalAsync>
where
    F: AsyncFn() -> R,
    R: PartialEq,
{
    /// Run the signal with the current inputs
    async fn run(&mut self) {
        // if I can't borrow (cause it is running), we skip execution
        if let Ok(mut _self) = self.0.try_borrow_mut() {
            _self.run_async().await;
        }
    }
}

impl<R, F, I> Signal<R, F, (_RootSignalAsync, I)>
where
    F: AsyncFn(I) -> R,
    R: PartialEq,
{
    /// Create a new async root signals
    pub async fn async_root(callback: F, init: I) -> Self {
        let value = callback(init).await;
        Self::_new(callback, value)
    }

    /// Run the signal with the provided inputs
    pub async fn run(&mut self, input: I) {
        // Async signals are not safe from race conditions, so we don't run them if they are borrowed
        if let Ok(mut _self) = self.0.try_borrow_mut() {
            let res = (_self.callback)(input).await;
            __signal_propagate!(_self, res);
        }
    }
}

//////////////////////////////////////////////////////////// Tests

#[cfg(test)]
mod tests {
    use futures::join;
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

    use crate::{signal, signals::Signal, utils::yield_ev};

    wasm_bindgen_test_configure!(run_in_browser);

    #[wasm_bindgen_test]
    async fn one_async() {
        let resource = signal!(@a async || {
            yield_ev(2).await;
            5
        });
        let signal = signal!(@s |t: &u32| t + 1, resource);

        assert_eq!(*signal.get(), 6);
    }

    #[wasm_bindgen_test]
    async fn two_async() {
        let (r1, r2) = join!(
            async {
                signal!(@a async || {
                    yield_ev(2).await;
                    5
                })
            },
            async {
                signal!(@a async || {
                    yield_ev(1).await;
                    3
                })
            }
        );
        let signal = signal!(@s |t1: &u32, t2: &u32| t1 + t2, r1, r2);

        assert_eq!(*signal.get(), 8);
    }

    #[wasm_bindgen_test]
    async fn diamond_shape() {
        let r1 = Signal::async_root(async |v| v + 1, 0_u32).await;
        let _r1 = r1.clone();
        let r2 = signal!(@a async |b: &u32| b+1, _r1);
        let r3 = signal!(@a async |b: &u32| b+3, r1);
        let r4 = signal!(@a async |c: &u32, d: &u32| c*d, r2, r3);

        assert_eq!(*r4.get(), 8);
    }

    #[wasm_bindgen_test]
    async fn retrigger() {
        let mut r1 = Signal::async_root(async |v| v + 1, 0_u32).await;
        let _r1 = r1.clone();
        let r2 = signal!(@a async |t: &u32| t*2, _r1);

        assert_eq!(*r2.get(), 2);

        r1.run(2).await;
        // need to wait, we push new signal callbacks on the micro queue
        yield_ev(1).await;
        assert_eq!(*r2.get(), 6);
    }
}

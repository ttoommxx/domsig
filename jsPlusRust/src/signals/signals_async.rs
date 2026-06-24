use crate::signals::{_RootSignalAsync, _SignalAsync, Signal, SignalInternal, SignalTrait};
use async_trait::async_trait;

//////////////////////////////////////////////////////////// Internal structure implementation
/// This implementation is only for signals that are dependencies, so not root signals

#[async_trait(?Send)]
impl<R, F> SignalTrait for SignalInternal<R, F, _SignalAsync>
where
    F: AsyncFn() -> R,
    R: PartialEq,
{
    fn schedule_sync(&mut self) {}

    /// This function is not safe for concurrency so always trigger via "run" from Signal initially
    async fn schedule_async(&mut self) {
        let res = (self.callback)().await;
        self.propagate(res);
    }

    fn is_queued(&self) -> bool {
        self.is_queued
    }

    fn set_queue(&mut self, value: bool) {
        self.is_queued = value;
    }
}

//////////////////////////////////////////////////////////// Signal type APIs

/// Implementation for derived signals
impl<R, F> Signal<R, F, _SignalAsync>
where
    F: AsyncFn() -> R,
    R: PartialEq,
{
    /// Run the signal with the current inputs
    pub async fn run(&self) {
        // I might be borrowing when I am awaiting on the callback to finish, so in this case we skip.
        if let Ok(mut _self) = self.0.try_borrow_mut() {
            _self.schedule_async().await;
        }
    }

    /// Create a new async signals
    pub(crate) async fn async_new(callback: F) -> Self {
        let value = callback().await;
        Self::new(callback, value)
    }
}

/// Implementation for root signals
impl<R, F, I> Signal<R, F, (_RootSignalAsync, I)>
where
    F: AsyncFn(I) -> R,
    R: PartialEq,
{
    /// Run the signal with the provided inputs
    pub async fn run(&self, input: I) {
        // Async signals are not safe from race conditions, so we don't run them if they are borrowed
        if let Ok(mut _self) = self.0.try_borrow_mut() {
            let res = (_self.callback)(input).await;
            _self.propagate(res);
        }
    }

    /// Create a new async root signals
    pub(crate) async fn async_root(callback: F, init: I) -> Self {
        let value = callback(init).await;
        Self::new(callback, value)
    }
}

//////////////////////////////////////////////////////////// Tests

#[cfg(test)]
mod tests {
    use futures::join;
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

    use crate::{signals::signal, utils::yield_ev};

    wasm_bindgen_test_configure!(run_in_browser);

    #[wasm_bindgen_test]
    async fn one_async() {
        let resource = signal!(@async async || {
            yield_ev(2).await;
            5
        })
        .await;
        let signal = signal!(@sync |t: &u32| t + 1, resource);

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
        let signal = signal!(@sync |t1: &u32, t2: &u32| t1 + t2, r1, r2);

        assert_eq!(*signal.get(), 8);
    }

    #[wasm_bindgen_test]
    async fn diamond_shape() {
        let r1 = signal!(@aroot async |v| v + 1, 0_u32).await;
        let _r1 = r1.clone();
        let r2 = signal!(@async async |b: &u32| b+1, _r1).await;
        let r3 = signal!(@async async |b: &u32| b+3, r1).await;
        let r4 = signal!(@async async |c: &u32, d: &u32| c*d, r2, r3).await;

        assert_eq!(*r4.get(), 8);
    }

    #[wasm_bindgen_test]
    async fn retrigger() {
        let r1 = signal!(@aroot async |v| v + 1, 0_u32).await;
        let _r1 = r1.clone();
        let r2 = signal!(@async async |t: &u32| t*2, _r1).await;

        assert_eq!(*r2.get(), 2);

        r1.run(2).await;
        // need to wait, we push new signal callbacks on the micro queue
        yield_ev(1).await;
        assert_eq!(*r2.get(), 6);
    }
}

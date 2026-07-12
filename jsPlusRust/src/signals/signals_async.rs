use std::rc::Rc;

use futures::FutureExt;

use crate::signals::{MaybeFuture, Signal, SignalInternal, SignalTrait};

//////////////////////////////////////////////////////////// Internal structure implementation

/// Token used to indicate asynchronous signals.
pub(crate) struct SignalAsync<I>(I);

impl<R, F> SignalTrait for SignalInternal<R, F, SignalAsync<()>>
where
    F: AsyncFn(()) -> R + 'static,
    R: PartialEq + 'static,
{
    fn execute_schedule(self: Rc<Self>) -> MaybeFuture {
        Some(
            (async move {
                let res = (self.callback)(()).await;
                self.propagate(res);
            })
            .boxed_local(),
        )
    }
}

//////////////////////////////////////////////////////////// Signal type APIs

/// Implementation for root signals
impl<R, F, I> Signal<R, F, SignalAsync<I>>
where
    F: AsyncFn(I) -> R,
    R: PartialEq,
{
    /// Run the signal with the current inputs
    pub async fn run(&self, input: I) {
        let res = (self.0.callback)(input).await;
        self.0.propagate(res);
    }

    /// Create a new async signals
    pub(crate) async fn async_new(callback: F, input: I) -> Self {
        let value = callback(input).await;
        Self::new(callback, value)
    }
}

/// Implementation for derived signals
impl<R, F> Signal<R, F, SignalAsync<()>>
where
    F: AsyncFn(()) -> R,
    R: PartialEq,
{
    /// Run the signal with the current inputs
    pub async fn trigger(&self) {
        self.run(()).await;
    }
}

//////////////////////////////////////////////////////////// Tests

#[cfg(test)]
mod tests {
    use futures::join;
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

    use crate::{signals::signal, utils::tests::yield_ev};

    wasm_bindgen_test_configure!(run_in_browser);

    #[wasm_bindgen_test]
    async fn one_async() {
        let resource = signal!(@async async || {
            yield_ev(2).await;
            5
        })
        .await;
        let signal = signal!(|t: &u32| t + 1, resource);

        assert_eq!(*signal.get().as_ref(), 6);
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

        assert_eq!(*signal.get().as_ref(), 8);
    }

    #[wasm_bindgen_test]
    async fn diamond_shape() {
        let r1 = signal!(@async 0_u32 => async |v| v + 1).await;
        let _r1 = r1.clone();
        let r2 = signal!(@async async |b: &u32| b+1, _r1).await;
        let r3 = signal!(@async async |b: &u32| format!("{}", b+3), r1).await;
        let r4 = signal!(@async async |c: &u32, d: &String| format!("{} {}",c,d), r2, r3).await;

        assert_eq!(*r4.get().as_ref(), "2 4");
    }

    #[wasm_bindgen_test]
    async fn retrigger() {
        let r1 = signal!(@async 0_u32 => async |v| v + 1).await;
        let _r1 = r1.clone();
        let r2 = signal!(@async async |t: &u32| t*2, _r1).await;

        assert_eq!(*r2.get().as_ref(), 2);

        r1.run(2).await;
        // need to wait, we push new signal callbacks on the micro queue
        yield_ev(1).await;
        assert_eq!(*r2.get().as_ref(), 6);
    }
}

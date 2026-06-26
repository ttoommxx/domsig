use async_trait::async_trait;

use crate::signals::{Signal, SignalInternal, SignalTrait};

//////////////////////////////////////////////////////////// Internal structure implementation
/// This implementation is only for signals that are dependencies, so not root signals

/// Token to scope synchronous signals. I=() is a derived signal.
pub(crate) struct _SignalSync<I>(I);

#[async_trait(?Send)]
impl<R, F, I> SignalTrait<I> for SignalInternal<R, F, _SignalSync<I>>
where
    F: Fn(I) -> R,
    R: PartialEq,
{
    fn schedule_sync(&mut self, input: I) {
        let res = (self.callback)(input);
        self.propagate(res);
    }

    /// The internal callback is non async and so this is safe to run without concurrency problems
    async fn schedule_async(&mut self, input: I) {
        self.schedule_sync(input);
    }

    fn try_queue(&mut self) -> bool {
        if self.is_queued {
            false
        } else {
            self.is_queued = true;
            true
        }
    }

    fn set_free(&mut self) {
        self.is_queued = false;
    }
}

//////////////////////////////////////////////////////////// Signal type APIs

/// Implementation for derived signals
impl<R, F, I> Signal<R, F, _SignalSync<I>>
where
    F: Fn(I) -> R,
    R: PartialEq,
{
    /// Run the signal with the current inputs
    pub fn run(&self, input: I) {
        self.0.borrow_mut().schedule_sync(input);
    }

    /// Create a new signal
    pub(crate) fn sync_new(callback: F, input: I) -> Self {
        let value = callback(input);
        Self::new(callback, value)
    }
}

/// Implementation for derived signals
impl<R, F> Signal<R, F, _SignalSync<()>>
where
    F: Fn(()) -> R,
    R: PartialEq,
{
    /// Run the signal with the current inputs
    pub fn trigger(&self) {
        self.run(());
    }
}

//////////////////////////////////////////////////////////// Tests

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, rc::Rc};

    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

    use crate::{signals::signal, utils::yield_ev};

    wasm_bindgen_test_configure!(run_in_browser);

    // CREATE

    #[wasm_bindgen_test]
    fn dependency_simple() {
        let sig_root = signal!(@root |t: u32| t + 1, 0);
        let sig_depth1 = signal!(@sync |t: &u32| t + 1, sig_root);
        let sig_depth2 = signal!(@sync |t: &u32| t + 1, sig_depth1);

        assert_eq!(*sig_depth2.get(), 3);
    }

    // remember, for more than 1 variable we batch in microqueue!
    #[wasm_bindgen_test]
    fn dependency_diamond() {
        let sig_root = signal!(@sync || 1_u32);
        let _sig_root = sig_root.clone();
        let sig_1 = signal!(@sync |t: &u32| t + 1, sig_root);
        let sig_2 = signal!(@sync |t: &u32| t + 3, _sig_root);
        let sig_leaf = signal!(@sync |t1: &u32, t2: &u32| t1 + t2, sig_1, sig_2);

        assert_eq!(*sig_leaf.get(), 6);
    }

    // DEPENDENCY

    #[wasm_bindgen_test]
    async fn self_dependency() {
        let mut v = 0;
        let signal = signal!(@root |c| c + 1, v);
        v += 2;
        signal.run(v);

        assert_eq!(*signal.get(), 3);
    }

    #[wasm_bindgen_test]
    async fn dependency_multi_no_change() {
        let sig_root = signal!(@sync || 1);
        let sig_root_clone = sig_root.clone();
        let sig_root_clone2 = sig_root.clone();
        let sig_der_1 = signal!(@sync |c: &i32| *c, sig_root_clone);
        let sig_der_1_clone = sig_der_1.clone();
        let sig_der_2 = signal!(@sync |c: &i32| { -*c }, sig_root_clone2);
        let sig_der_2_clone = sig_der_2.clone();
        let _sig_leaf = signal!(@sync
            |c1: &i32, c2: &i32| { *c1 + *c2 },
            sig_der_1_clone,
            sig_der_2_clone
        );
        let runs = Rc::new(RefCell::new(0));
        let _runs = runs.clone();

        let _sig_end = signal!(@sync
            |_c1, _c2| { *_runs.borrow_mut() += 1 },
            sig_der_1,
            sig_der_2
        );
        sig_root.trigger();

        yield_ev(1).await;

        assert_eq!(*runs.borrow(), 1);
    }
}

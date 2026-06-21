use async_trait::async_trait;
use web_sys::js_sys::futures::spawn_local;

use crate::{
    __signal_propagate,
    signals::{_RootSignalSync, _SignalSync, Signal, SignalInteral, SignalTrait},
};

//////////////////////////////////////////////////////////// Trait implementation

#[async_trait(?Send)]
impl<R, F> SignalTrait for SignalInteral<R, F, _SignalSync>
where
    F: Fn() -> R,
    R: PartialEq,
{
    fn run(&mut self) {
        let res = (self.callback)();
        __signal_propagate!(self, res);
    }

    /// The internal callback is non async and so this is safe to run without concurrency problems
    async fn run_async(&mut self) {
        self.run();
    }

    fn is_queued(&self) -> bool {
        self.is_queued
    }

    fn set_queue(&mut self, value: bool) {
        self.is_queued = value;
    }
}

//////////////////////////////////////////////////////////// APIs

impl<R, F> Signal<R, F, _SignalSync>
where
    F: Fn() -> R,
    R: PartialEq,
{
    /// Run the signal with the current inputs
    pub fn run(&mut self) {
        self.0.borrow_mut().run();
    }
}

impl<R, F, I> Signal<R, F, (_RootSignalSync, I)>
where
    F: Fn(I) -> R,
    R: PartialEq,
{
    /// Create a new root signals
    pub fn root(callback: F, init: I) -> Self {
        let value = callback(init);
        Self::_new(callback, value)
    }

    /// Run the signal with the provided input
    pub fn run(&mut self, input: I) {
        let mut _self = self.0.borrow_mut();
        let res = (_self.callback)(input);
        __signal_propagate!(_self, res);
    }
}

//////////////////////////////////////////////////////////// Tests

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, rc::Rc};

    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

    use crate::utils::yield_ev;
    use crate::{signal, signals::Signal};

    wasm_bindgen_test_configure!(run_in_browser);

    // CREATE

    #[wasm_bindgen_test]
    fn dependency_simple() {
        let sig_root = Signal::root(|t: u32| t + 1, 0);
        let sig_depth1 = signal!(@s |t: &u32| t + 1, sig_root);
        let sig_depth2 = signal!(@s |t: &u32| t + 1, sig_depth1);

        assert_eq!(*sig_depth2.get(), 3);
    }

    // remember, for more than 1 variable we batch in microqueue!
    #[wasm_bindgen_test]
    fn dependency_diamond() {
        let sig_root = signal!(@s || 1_u32);
        let _sig_root = sig_root.clone();
        let sig_1 = signal!(@s |t: &u32| t + 1, sig_root);
        let sig_2 = signal!(@s |t: &u32| t + 3, _sig_root);
        let sig_leaf = signal!(@s |t1: &u32, t2: &u32| t1 + t2, sig_1, sig_2);

        assert_eq!(*sig_leaf.get(), 6);
    }

    // DEPENDENCY

    #[wasm_bindgen_test]
    async fn self_dependency() {
        let mut v = 0;
        let mut signal = Signal::root(|c| c + 1, v);
        v += 2;
        signal.run(v);

        assert_eq!(*signal.get(), 3);
    }

    #[wasm_bindgen_test]
    async fn dependency_multi_no_change() {
        let mut sig_root = signal!(@s || 1);
        let sig_root_clone = sig_root.clone();
        let sig_root_clone2 = sig_root.clone();
        let sig_der_1 = signal!(@s |c: &i32| *c, sig_root_clone);
        let sig_der_1_clone = sig_der_1.clone();
        let sig_der_2 = signal!(@s |c: &i32| { -*c }, sig_root_clone2);
        let sig_der_2_clone = sig_der_2.clone();
        let _sig_leaf = signal!(@s
            |c1: &i32, c2: &i32| { *c1 + *c2 },
            sig_der_1_clone,
            sig_der_2_clone
        );
        let runs = Rc::new(RefCell::new(0));
        let _runs = runs.clone();

        let _sig_end = signal!(@s
            |_c1, _c2| { *_runs.borrow_mut() += 1 },
            sig_der_1,
            sig_der_2
        );
        sig_root.run();

        yield_ev(1).await;

        assert_eq!(*runs.borrow(), 1);
    }
}

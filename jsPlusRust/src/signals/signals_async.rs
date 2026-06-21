use async_trait::async_trait;
use wasm_bindgen::JsValue;
use web_sys::{Element, console, js_sys::futures::spawn_local};

use crate::{
    signal,
    signals::{_SignalAsync, Signal, SignalInteral, SignalTrait},
    template::ParseAttr,
};

//////////////////////////////////////////////////////////// Trait implementation

#[async_trait(?Send)]
impl<R, F> SignalTrait for SignalInteral<R, F, _SignalAsync>
where
    F: AsyncFn() -> R,
    R: PartialEq,
{
    /// N/A
    fn run(&mut self) {}

    /// This function is not safe for concurrency so always trigger via "run" from Signal initially
    async fn run_async(&mut self) {
        let res = (self.callback)().await;
        if res != self.value {
            self.value = res;
            for dep in &self.dependencies {
                let mut _dep = dep.borrow_mut();
                // if not queued, move execution to the microqueue
                if !_dep.is_queued() {
                    _dep.set_queue(true);
                    let dep = dep.clone();
                    spawn_local(async move {
                        let mut _dep = dep.borrow_mut();
                        _dep.run_async().await;
                        _dep.set_queue(false);
                    })
                }
            }
        }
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
    async fn run(&mut self) {
        // if I can't borrow (cause it is running), we skip execution
        if let Ok(mut _self) = self.0.try_borrow_mut() {
            _self.run_async().await;
        }
    }
}

//////////////////////////////////////////////////////////// Templating

impl<F> ParseAttr for Signal<String, F, _SignalAsync>
where
    F: AsyncFn() -> String + 'static,
{
    fn adapt(self, node: &Element, attr: &str) -> Result<(), JsValue> {
        // create a new signal that changes the value of the attribute at need
        let node_clone = node.clone();
        let attr_clone = attr.to_string();
        signal!(@s
            |v: &str| {
                if let Err(e) = node_clone.set_attribute(attr_clone.as_str(), v) {
                    console::error_1(&e);
                }
            },
            self
        );
        Ok(())
    }
}

//////////////////////////////////////////////////////////// Tests

#[cfg(test)]
mod tests {
    use std::{
        cell::{Cell, RefCell},
        rc::Rc,
    };

    use futures::join;
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

    use crate::{signal, utils::yield_ev};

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
        let r1 = signal!(@a async || 1_u32);
        let _r1 = r1.clone();
        let r2 = signal!(@a async |b: &u32| b+1, _r1);
        let r3 = signal!(@a async |b: &u32| b+3, r1);
        let r4 = signal!(@a async |c: &u32, d: &u32| c*d, r2, r3);

        assert_eq!(*r4.get(), 8);
    }

    #[wasm_bindgen_test]
    async fn retrigger() {
        // TODO: implement root signals
        // let c = Cell::new(0);
        // let mut signal = signal!(@a async move || {
        //     let t = c.get()+1;
        //     c.set(t);
        //     t
        // });
        // let _s = signal.clone();
        // let signal2 = signal!(@a async |t: &u32| t*2, _s);

        // signal.run().await;
        // signal.run().await;

        // assert_eq!(*signal2.get(), 8);
    }
}

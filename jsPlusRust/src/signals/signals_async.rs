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
    use futures::join;
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

    use crate::{signal, utils::to_microq};

    wasm_bindgen_test_configure!(run_in_browser);

    #[wasm_bindgen_test]
    async fn one_async() {
        let resource = signal!(@a async || {
            to_microq(2).await;
            5
        });
        let signal = signal!(@s |t| t + 1, resource);

        assert_eq!(*signal.get(), 6);
    }

    #[wasm_bindgen_test]
    async fn two_async() {
        let (r1, r2) = join!(
            async {
                signal!(@a async || {
                    to_microq(2).await;
                    5
                })
            },
            async {
                signal!(@a async || {
                    to_microq(1).await;
                    3
                })
            }
        );
        let signal = signal!(@s |t1, t2| t1 + t2, r1, r2);

        assert_eq!(*signal.get(), 8);
    }
}

use std::{
    cell::{Ref, RefCell},
    marker::PhantomData,
    rc::Rc,
};

use async_trait::async_trait;
use wasm_bindgen::JsValue;
use web_sys::{Element, console, js_sys::futures::spawn_local};

use crate::{
    signal,
    signals::{_SignalAsync, SignalInteral, SignalTrait},
    template::ParseAttr,
};

//////////////////////////////////////////////////////////// Trait implementation

#[async_trait(?Send)]
impl<R, F> SignalTrait for SignalInteral<R, F, _SignalAsync>
where
    F: AsyncFn() -> R,
    R: PartialEq,
{
    fn run(&mut self) {}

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

pub struct Resource<R, F>(Rc<RefCell<SignalInteral<R, F, _SignalAsync>>>);

impl<R, F> Clone for Resource<R, F> {
    fn clone(&self) -> Self {
        Resource(self.0.clone())
    }
}

//////////////////////////////////////////////////////////// APIs

impl<R, F> Resource<R, F>
where
    F: AsyncFn() -> R,
    R: PartialEq,
{
    pub fn get(&self) -> Ref<'_, R> {
        Ref::map(self.0.borrow(), |s| &s.value)
    }

    async fn run(&mut self) {
        // if I can't borrow (cause it is running), we skip execution
        if let Ok(mut _self) = self.0.try_borrow_mut() {
            _self.run_async().await;
        }
    }

    pub async fn new(callback: F) -> Self {
        let value = callback().await;
        Self(Rc::new(RefCell::new(SignalInteral {
            callback,
            value,
            dependencies: Vec::new(),
            is_queued: false,
            _type: PhantomData,
        })))
    }

    pub(crate) fn add_dependency(&self, sig: Rc<RefCell<dyn SignalTrait>>) {
        self.0.borrow_mut().dependencies.push(sig);
    }
}

//////////////////////////////////////////////////////////// Templating

impl<F> ParseAttr for Resource<String, F>
where
    F: AsyncFn() -> String + 'static,
{
    fn adapt(self, node: &Element, attr: &str) -> Result<(), JsValue> {
        // create a new signal that changes the value of the attribute at need
        let node_clone = node.clone();
        let attr_clone = attr.to_string();
        signal!(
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

    use crate::{signal, signals::Resource, utils::to_microq};

    wasm_bindgen_test_configure!(run_in_browser);

    #[wasm_bindgen_test]
    async fn one_async() {
        let resource = Resource::new(async || {
            to_microq(2).await;
            5
        })
        .await;
        let signal = signal!(|t| t + 1, resource);

        assert_eq!(*signal.get(), 6);
    }

    #[wasm_bindgen_test]
    async fn two_async() {
        let (r1, r2) = join!(
            Resource::new(async || {
                to_microq(2).await;
                5
            }),
            Resource::new(async || {
                to_microq(1).await;
                3
            })
        );
        let signal = signal!(|t1, t2| t1 + t2, r1, r2);

        assert_eq!(*signal.get(), 8);
    }
}

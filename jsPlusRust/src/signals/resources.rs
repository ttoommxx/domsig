use std::{
    cell::{Ref, RefCell},
    rc::Rc,
};

use wasm_bindgen::JsValue;
use web_sys::{Element, console, js_sys::futures::spawn_local};

use crate::{signal, signals::SignalTrait, template::ParseAttr};

//////////////////////////////////////////////////////////// Internal structure and traits

struct ResourceInteral<R, F> {
    callback: F,
    value: R,
    // dependencies are actually normal signals so use the usual trait here
    dependencies: Vec<Rc<RefCell<dyn SignalTrait>>>,
}

pub struct Resource<R, F>(Rc<RefCell<ResourceInteral<R, F>>>);

impl<R, F> Clone for Resource<R, F> {
    fn clone(&self) -> Self {
        Resource(self.0.clone())
    }
}

//////////////////////////////////////////////////////////// Resources APIs

impl<R, F> Resource<R, F>
where
    F: AsyncFn() -> R,
    R: PartialEq,
{
    pub fn get(&self) -> Ref<'_, R> {
        Ref::map(self.0.borrow(), |s| &s.value)
    }

    pub async fn new(callback: F) -> Self {
        let value = callback().await;
        Self(Rc::new(RefCell::new(ResourceInteral {
            callback,
            value,
            dependencies: Vec::new(),
        })))
    }

    async fn run(&mut self) {
        // if I can't borrow (cause it is running), we skip execution
        if let Ok(mut _self) = self.0.try_borrow_mut() {
            let res = (_self.callback)().await;
            if res != _self.value {
                _self.value = res;
                for dep in &_self.dependencies {
                    if !*dep.borrow_mut().queued() {
                        *dep.borrow_mut().queued() = true;
                        let dep = dep.clone();
                        spawn_local(async move { dep.borrow_mut().run() })
                    }
                }
            }
        }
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

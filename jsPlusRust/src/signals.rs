use std::{
    cell::{Ref, RefCell},
    rc::Rc,
};

use wasm_bindgen::prelude::JsValue;
use web_sys::{Element, console, js_sys::futures::spawn_local};

use crate::template::ParseAttr;

//////////////////////////////////////////////////////////// INTERNAL STRUCTURE + TRAIT

pub(crate) struct SignalInteral<R, F> {
    pub(crate) callback: F,
    pub(crate) output: R,
    pub(crate) dependencies: Vec<Rc<RefCell<dyn SignalTrait>>>,
    pub(crate) is_queued: bool,
}

pub(crate) trait SignalTrait {
    fn run(&mut self);
    fn queued(&mut self) -> &mut bool;
}

impl<R, F> SignalTrait for SignalInteral<R, F>
where
    F: Fn() -> R,
    R: PartialEq,
{
    fn run(&mut self) {
        let res = (self.callback)();
        if res != self.output {
            self.output = res;
            for dep in &self.dependencies {
                // if not queued, move execution to the microqueue
                if !*dep.borrow_mut().queued() {
                    *dep.borrow_mut().queued() = true;
                    let dep = dep.clone();
                    spawn_local(async move { dep.borrow_mut().run() })
                }
            }
        }
        *self.queued() = false;
    }

    fn queued(&mut self) -> &mut bool {
        &mut self.is_queued
    }
}

//////////////////////////////////////////////////////////// SIGNAL APIS

pub struct Signal<R, F>(pub(crate) Rc<RefCell<SignalInteral<R, F>>>);

impl<R, F> Clone for Signal<R, F> {
    fn clone(&self) -> Self {
        Signal(self.0.clone())
    }
}

impl<R, F> Signal<R, F>
where
    F: Fn() -> R,
    R: PartialEq,
{
    pub fn get(&self) -> Ref<'_, R> {
        Ref::map(self.0.borrow(), |s| &s.output)
    }

    pub fn run(&mut self) {
        self.0.borrow_mut().run();
    }

    pub(crate) fn new(callback: F) -> Self {
        Self(Rc::new(RefCell::new(SignalInteral {
            output: callback(),
            callback,
            dependencies: Vec::new(),
            is_queued: false,
        })))
    }

    pub(crate) fn add_dependency(&self, sig: Rc<RefCell<dyn SignalTrait>>) {
        self.0.borrow_mut().dependencies.push(sig);
    }
}

#[macro_export]
macro_rules! signal {
    ($callback:expr $(, $sig:expr)*) => {{
        use $crate::signals::SignalTrait;
        use std::cell::RefCell;
        use std::rc::Rc;

        // save callbacks to add the signal to parent signals
        let add_deps: [Box<dyn FnOnce(Rc<RefCell<dyn SignalTrait>>)>; _] = [
            $({
                let sig_clone = $sig.clone();
                Box::new(move |s| sig_clone.add_dependency(s))
            },)*
        ];

        // create the signal
        let sig_callback = move || ($callback)( $( &*$sig.get(), )* );
        let signal = $crate::signals::Signal::new(sig_callback);

        // register the signal as a dependency
        for add_dependency in add_deps {
            add_dependency(signal.0.clone());
        }

        // return the signal
        signal
    }};
}

//////////////////////////////////////////////////////////// TEMPLATING

impl<F> ParseAttr for Signal<String, F>
where
    F: Fn() -> String + 'static,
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

//////////////////////////////////////////////////////////// TESTS

// TODO: setup tests signals (maybe do async first!)
#[cfg(test)]
mod tests {
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

    wasm_bindgen_test_configure!(run_in_browser);

    // CREATE

    #[wasm_bindgen_test]
    async fn dependency_simple() {
        let sig_root = signal!(|| 1_u32);
        let sig_depth1 = signal!(|t: &u32| t + 1, sig_root);
        let sig_depth2 = signal!(|t: &u32| t + 1, sig_depth1);

        assert_eq!(*sig_depth2.get(), 3);
    }

    // remember, for more than 1 variable we batch in microqueue!
    #[wasm_bindgen_test]
    async fn dependency_diamond() {
        let sig_root = signal!(|| 1_u32);
        let _sig_root = sig_root.clone();
        let sig_1 = signal!(|t: &u32| t + 1, sig_root);
        let sig_2 = signal!(|t: &u32| t + 3, _sig_root);
        let sig_leaf = signal!(|t1: &u32, t2: &u32| t1 + t2, sig_1, sig_2);

        assert_eq!(*sig_leaf.get(), 6);
    }

    // DEPENDENCY

    // TODO: from here
}

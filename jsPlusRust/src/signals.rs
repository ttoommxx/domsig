use std::{
    cell::{Ref, RefCell},
    rc::Rc,
};

use wasm_bindgen::prelude::JsValue;
use web_sys::{Element, console};

use crate::template::ParseAttr;

//////////////////////////////////////////////////////////// INTERNAL STRUCTURE + TRAIT

pub(crate) struct SignalInteral<R, F> {
    pub(crate) callback: F,
    pub(crate) output: RefCell<R>,
    pub(crate) dependencies: RefCell<Vec<Rc<dyn SignalTrait>>>,
}

pub(crate) trait SignalTrait {
    fn run(&self);
}

impl<R, F> SignalTrait for SignalInteral<R, F>
where
    F: Fn() -> R,
    R: PartialEq,
{
    fn run(&self) {
        let res = (self.callback)();
        if &res != &*self.output.borrow() {
            *self.output.borrow_mut() = res;
            for sig in &*self.dependencies.borrow() {
                sig.run();
            }
        }
    }
}

//////////////////////////////////////////////////////////// SIGNAL APIS

pub struct Signal<R, F>(pub(crate) Rc<SignalInteral<R, F>>);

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
        self.0.output.borrow()
    }
    pub fn run(&self) {
        SignalTrait::run(&self.0 as &SignalInteral<_, _>);
    }

    pub(crate) fn new(callback: F) -> Self {
        Self(Rc::new(SignalInteral {
            output: RefCell::new(callback()),
            callback,
            dependencies: RefCell::new(Vec::new()),
        }))
    }

    pub(crate) fn add_dependency(&self, sig: Rc<dyn SignalTrait>) {
        self.0.dependencies.borrow_mut().push(sig);
    }
}

#[macro_export]
macro_rules! signal {
    ($callback:expr $(, $sig:expr)*) => {{
        use std::rc::Rc;
        use $crate::signals::SignalTrait;

        // save callbacks to add the signal to parent signals
        let add_deps: [Box<dyn FnOnce(Rc<dyn SignalTrait>)>; _] = [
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

// TODO: must add a signal top level that any other signal depend on, so that I can drop that one
// TODO: refactor folders

//////////////////////////////////////////////////////////// TESTS

// TODO: setup tests signals (maybe do async first!)
#[cfg(test)]
mod tests {
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

    wasm_bindgen_test_configure!(run_in_browser);

    #[wasm_bindgen_test]
    fn delete_me() {
        // TODO: change this
        let mut signal1 = signal!(|| 5u32);
        let signal2 = signal!(|| 10u64);
        let _sig1 = signal1.clone();
        let signal3 = signal!(|t1: &u32, t2: &u64| { *t1 as u64 + *t2 }, _sig1, signal2);

        signal1.run();
    }
}

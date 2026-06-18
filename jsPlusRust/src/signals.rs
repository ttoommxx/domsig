use std::{
    cell::{Ref, RefCell},
    rc::Rc,
};

use wasm_bindgen::{JsCast, prelude::JsValue};
use web_sys::{Element, HtmlElement, console};

use crate::template::ParseAttr;

//////////////////////////////////////////////////////////// INTERNAL STRUCTURE + TRAIT

pub(crate) struct SignalInteral<R, F> {
    pub(crate) callback: F,
    pub(crate) output: R,
    pub(crate) dependencies: Vec<Rc<RefCell<dyn SignalTrait>>>,
}

pub(crate) trait SignalTrait {
    fn run(&mut self);
}

impl<R, F> SignalTrait for SignalInteral<R, F>
where
    F: FnMut() -> R,
    R: PartialEq,
{
    fn run(&mut self) {
        let res = (self.callback)();
        if res != self.output {
            self.output = res;
            for sig in &self.dependencies {
                sig.borrow_mut().run();
            }
        }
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
    F: FnMut() -> R,
    R: PartialEq,
{
    pub fn get(&self) -> Ref<'_, R> {
        Ref::map(self.0.borrow(), |sig| &sig.output)
    }

    pub fn run(&mut self) {
        SignalTrait::run(&mut self.0.borrow_mut() as &mut SignalInteral<_, _>);
    }

    pub(crate) fn new(mut callback: F) -> Self {
        Self(Rc::new(RefCell::new(SignalInteral {
            output: callback(),
            callback,
            dependencies: Vec::new(),
        })))
    }

    pub(crate) fn add_dependency(&mut self, sig: Rc<RefCell<dyn SignalTrait>>) {
        self.0.borrow_mut().dependencies.push(sig);
    }
}

#[macro_export]
macro_rules! newSignal {
    ($callback:expr $(, $sig:expr)*) => {{
        use std::{
            cell::{RefCell},
            rc::Rc,
        };
        use $crate::signals::SignalTrait;

        // save callbacks to add the signal to parent signals
        let add_deps: [Box<dyn FnOnce(Rc<RefCell<dyn SignalTrait>>)>; _] = [
            $({
                let mut sig_clone = $sig.clone();
                Box::new(move |s| sig_clone.add_dependency(s))
            },)*
        ];

        // create the signal
        let mut mut_callback = $callback; // force it to be FnMut
        let mut sig_callback = move || (mut_callback)( $( &$sig.0.borrow().output, )* );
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
    F: FnMut() -> String + 'static,
{
    fn adapt(self, node: &Element, attr: &str) -> Result<(), JsValue> {
        // create a new signal that changes the value of the attribute at need
        let node_clone = node.clone();
        let attr_clone = attr.to_string();
        newSignal!(
            move |v: &str| {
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

    use crate::newSignal;

    wasm_bindgen_test_configure!(run_in_browser);

    #[wasm_bindgen_test]
    fn delete_me() {
        let mut signal1 = newSignal!(|| 5u32);
        let signal2 = newSignal!(|| 10u64);
        let _sig1 = signal1.clone();
        let signal3 = newSignal!(|t1: &u32, t2: &u64| { *t1 as u64 + *t2 }, _sig1, signal2);

        signal1.run();
    }
}

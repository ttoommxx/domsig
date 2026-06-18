use std::{
    cell::{Ref, RefCell},
    rc::{Rc, Weak},
};

use web_sys::Element;

use crate::template::{ParseAttr, ParseNode};

//////////////////////////////////////////////////////////// INTERNAL STRUCTURE + TRAIT

struct SignalInteral<R, F> {
    callback: F,
    output: R,
    dependencies: Vec<Weak<RefCell<dyn SignalTrait>>>,
}

pub(crate) trait SignalTrait {
    fn run(&mut self);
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
            self.dependencies.retain(|sig| {
                if let Some(sig) = sig.upgrade() {
                    sig.borrow_mut().run();
                    true
                } else {
                    false
                }
            });
        }
    }
}

//////////////////////////////////////////////////////////// SIGNAL APIS

pub struct Signal<R, F>(Rc<RefCell<SignalInteral<R, F>>>);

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
        Ref::map(self.0.borrow(), |sig| &sig.output)
    }

    pub fn run(&mut self) {
        SignalTrait::run(&mut self.0.borrow_mut() as &mut SignalInteral<_, _>);
    }

    pub(crate) fn add_dependency(&mut self, sig: Weak<RefCell<dyn SignalTrait>>) {
        self.0.borrow_mut().dependencies.push(sig);
    }

    pub(crate) fn downgrade(&self) -> Weak<RefCell<SignalInteral<R, F>>> {
        Rc::downgrade(&self.0)
    }
}

#[macro_export]
macro_rules! newSignal {
    ($callback:expr $(, $sig:expr)*) => {{
        // save callbacks to add the signal to parent signals
        let add_deps: [Box<dyn FnOnce(Weak<RefCell<dyn SignalTrait>>)>; _] = [
            $({
                let mut sig_clone = $sig.clone();
                Box::new(move |s| sig_clone.add_dependency(s))
            },)*
        ];

        // create the signal
        let callback = move || ($callback)( $( &$sig.0.borrow().output, )* );
        let output = callback();
        let signal = Signal(Rc::new(RefCell::new(SignalInteral{
            callback,
            output,
            dependencies: Vec::new()
        })));

        // register the signal as a dependency
        for dep_callback in add_deps {
            dep_callback(signal.downgrade());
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
    fn adapt(self, node: &Element, attr: &str) -> Result<(), wasm_bindgen::prelude::JsValue> {
        // create a new signal that changes the value of the attribute at need
        let node_clone = node.clone();
        let attr_clone = attr.to_string();
        // BAD: goes out of scope
        newSignal!(
            |v: &str| {
                node_clone
                    .set_attribute(attr_clone.as_str(), v)
                    .expect("Could not set the attribute");
            },
            self
        );
        Ok(())
    }
}

//////////////////////////////////////////////////////////// TESTS

#[cfg(test)]
mod tests {
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

    use crate::newSignal;

    wasm_bindgen_test_configure!(run_in_browser);

    // REFERENCES
}

fn test() {
    let signal1 = newSignal!(|| 5u32);
    let signal2 = newSignal!(|| 10u64);
    let signal2 = newSignal!(|t1: &u32, t2: &u64| { *t1 as u64 + *t2 }, signal1, signal2);
}

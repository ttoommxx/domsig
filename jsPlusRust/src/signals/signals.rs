use std::{
    cell::{Ref, RefCell},
    marker::PhantomData,
    rc::Rc,
};

use async_trait::async_trait;
use wasm_bindgen::prelude::JsValue;
use web_sys::{Element, console, js_sys::futures::spawn_local};

use crate::{
    signals::{_SignalSync, Signal, SignalInteral, SignalTrait},
    template::ParseAttr,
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
    pub fn get(&self) -> Ref<'_, R> {
        Ref::map(self.0.borrow(), |s| &s.value)
    }

    pub fn run(&mut self) {
        self.0.borrow_mut().run();
    }

    pub(crate) fn new(callback: F) -> Self {
        let value = callback();
        Self(Rc::new(RefCell::new(SignalInteral {
            value,
            callback,
            dependencies: Vec::new(),
            is_queued: false,
            _type: PhantomData,
        })))
    }

    pub(crate) fn add_dependency(&self, sig: Rc<RefCell<dyn SignalTrait>>) {
        self.0.borrow_mut().dependencies.push(sig);
    }
}

//////////////////////////////////////////////////////////// Generating macro

#[macro_export]
macro_rules! signal {
    ($callback:expr $(, $sig:expr)*) => {{
        use $crate::signals::{SignalTrait, Signal, _SignalSync};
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
        let signal = Signal::<_, _, _SignalSync>::new(sig_callback);

        // register the signal as a dependency
        for add_dependency in add_deps {
            add_dependency(signal.0.clone());
        }

        // return the signal
        signal
    }};
}

//////////////////////////////////////////////////////////// Templating

impl<F> ParseAttr for Signal<String, F, _SignalSync>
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

//////////////////////////////////////////////////////////// Tests

#[cfg(test)]
mod tests {
    use std::{
        cell::{Cell, RefCell},
        rc::Rc,
    };

    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

    use crate::utils::to_microq;

    wasm_bindgen_test_configure!(run_in_browser);

    // CREATE

    #[wasm_bindgen_test]
    fn dependency_simple() {
        let sig_root = signal!(|| 1_u32);
        let sig_depth1 = signal!(|t: &u32| t + 1, sig_root);
        let sig_depth2 = signal!(|t: &u32| t + 1, sig_depth1);

        assert_eq!(*sig_depth2.get(), 3);
    }

    // remember, for more than 1 variable we batch in microqueue!
    #[wasm_bindgen_test]
    fn dependency_diamond() {
        let sig_root = signal!(|| 1_u32);
        let _sig_root = sig_root.clone();
        let sig_1 = signal!(|t: &u32| t + 1, sig_root);
        let sig_2 = signal!(|t: &u32| t + 3, _sig_root);
        let sig_leaf = signal!(|t1: &u32, t2: &u32| t1 + t2, sig_1, sig_2);

        assert_eq!(*sig_leaf.get(), 6);
    }

    // DEPENDENCY

    #[wasm_bindgen_test]
    async fn self_dependency() {
        let c = Cell::new(0);
        let mut signal = signal!(|| {
            let mut v = c.get();
            v += 1;
            c.set(v);
            v
        });
        signal.run();
        to_microq(1).await;

        assert_eq!(*signal.get(), 2);
    }

    #[wasm_bindgen_test]
    async fn dependency_multi_no_change() {
        let mut sig_root = signal!(|| 1);
        let sig_root_clone = sig_root.clone();
        let sig_root_clone2 = sig_root.clone();
        let sig_der_1 = signal!(|c: &i32| *c, sig_root_clone);
        let sig_der_1_clone = sig_der_1.clone();
        let sig_der_2 = signal!(|c: &i32| { -*c }, sig_root_clone2);
        let sig_der_2_clone = sig_der_2.clone();
        let _sig_leaf = signal!(
            |c1: &i32, c2: &i32| { *c1 + *c2 },
            sig_der_1_clone,
            sig_der_2_clone
        );
        let runs = Rc::new(RefCell::new(0));
        let _runs = runs.clone();

        let _sig_end = signal!(
            |_c1, _c2| { *_runs.borrow_mut() += 1 },
            sig_der_1,
            sig_der_2
        );
        sig_root.run();

        to_microq(1).await;

        assert_eq!(*runs.borrow(), 1);
    }

    // ASYNC

    // TODO: from here
}

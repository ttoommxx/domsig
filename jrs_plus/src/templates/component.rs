use std::any::Any;

use wasm_bindgen::{
    JsValue,
    prelude::{ScopedClosure, wasm_bindgen},
};
use web_sys::{Element, HtmlElement, Node};

//////////////////////////////////////////////////////////// Web component

#[wasm_bindgen(inline_js = r#"
export class HtmlLifecycle extends HTMLElement {
    #onconnect;
    #ondisconnect;

    constructor(onconnect) {
        super();
        this.style.setProperty("display", "none", "important");
        this.setAttribute("role", "none");

        this.#onconnect = onconnect;
        this.#ondisconnect = null;
    }

    connectedCallback() {
        if (this.#onconnect != null) {
            const _onconnect = this.#onconnect;
            this.#onconnect = null;
            this.#ondisconnect = _onconnect(this);
        }
    }

    disconnectedCallback() {
        if (this.#ondisconnect != null) {
            const _ondisconnect = this.#ondisconnect;
            this.#ondisconnect = null;
            _ondisconnect(this);
        }
    }
}

customElements.define("jrs-lifecycle", HtmlLifecycle);
"#)]
extern "C" {
    #[wasm_bindgen(
        extends = HtmlElement,
        extends = Element,
        extends = Node,
        js_name = "HtmlLifecycle"
    )]
    pub type HtmlLifecycle;

    #[wasm_bindgen(constructor, js_class = "HtmlLifecycle")]
    pub(crate) fn new(
        closure: ScopedClosure<
            'static,
            dyn FnMut(HtmlLifecycle) -> Option<ScopedClosure<'static, dyn FnMut(HtmlLifecycle)>>,
        >,
    ) -> HtmlLifecycle;
}

//////////////////////////////////////////////////////////// Callbacks traits for lifecycle
///
/// We use trait to convert () to None and a closure to a Box<dyn FnOnce()> at compile time.

/// LifeCycleCallback is a trait used to identify if
/// the resut of a life cycle callback is a closure ( FnOnce() ) or nothing ( () ).
pub(crate) trait LifeCycleCallback {
    fn adapt(self) -> Option<Box<dyn FnOnce()>>;
}

impl LifeCycleCallback for () {
    fn adapt(self) -> Option<Box<dyn FnOnce()>> {
        None
    }
}

impl<F> LifeCycleCallback for F
where
    F: FnOnce() + 'static,
{
    fn adapt(self) -> Option<Box<dyn FnOnce()>> {
        Some(Box::new(self))
    }
}

//////////////////////////////////////////////////////////// Context

#[doc(hidden)]
pub struct Ctx {
    values: Vec<Box<dyn Any>>,
    callbacks: Vec<Box<dyn FnOnce() -> Option<Box<dyn FnOnce()>>>>,
}

impl Ctx {
    /// Generate a new context
    pub fn new() -> Self {
        Self {
            values: Vec::new(),
            callbacks: Vec::new(),
        }
    }

    /// Register a value to own and cleanup on disconnect.
    pub(crate) fn register_value(&mut self, value: impl Any) {
        self.values.push(Box::new(value));
    }

    /// Register a value to own and cleanup on disconnect.
    pub(crate) fn register_callback<F, G>(&mut self, value: F)
    where
        F: FnOnce() -> G + 'static,
        G: LifeCycleCallback,
    {
        self.callbacks
            .push(Box::new(|| LifeCycleCallback::adapt(value())));
    }

    pub fn attach_to_parent(self, node: &Node) -> Result<(), JsValue> {
        if !self.values.is_empty() || !self.callbacks.is_empty() {
            let lifecycle = self.generate_component()?;
            node.append_child(&lifecycle)?;
        }
        Ok(())
    }

    /// Cosume the context and generate the component
    pub(crate) fn generate_component(self) -> Result<HtmlLifecycle, JsValue> {
        let Ctx { callbacks, values } = self;
        let closure = ScopedClosure::once(move |_| {
            // run callbacks
            let disconnect_callbacks: Vec<Box<dyn FnOnce()>> = callbacks
                .into_iter()
                .flat_map(|post_render| post_render())
                .collect();
            // create a return value, this will take care of freeing owned values and run cleanupsd
            Some(ScopedClosure::once(move |_: HtmlLifecycle| {
                // run cleanups
                for callback in disconnect_callbacks {
                    callback();
                }
                // drop owned values
                drop(values);
            }))
        });
        Ok(HtmlLifecycle::new(closure))
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::Cell, rc::Rc};

    use wasm_bindgen::JsCast;
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};
    use web_sys::Element;

    use crate::{templates::Ctx, utils::tests::generate_div};

    wasm_bindgen_test_configure!(run_in_browser);

    // Sync component

    #[wasm_bindgen_test]
    fn simple_component() {
        let component = Ctx::new().generate_component().unwrap();
        let div = generate_div();
        div.append_child(&component).unwrap();

        let js_plus: Element = div.first_child().unwrap().dyn_into().unwrap();
        assert_eq!(js_plus.tag_name(), "JRS-LIFECYCLE");
    }

    // Lifecycles

    #[wasm_bindgen_test]
    fn post_render() {
        let res = Rc::new(Cell::new(false));

        let _res = res.clone();
        let mut ctx = Ctx::new();
        ctx.register_callback(move || _res.set(true));
        let component = ctx.generate_component().unwrap();

        generate_div().append_child(&component).unwrap();

        assert!(res.get());
    }

    #[wasm_bindgen_test]
    fn multi_ordered_post_render() {
        let res = Rc::new(Cell::new(0));

        let res1 = res.clone();
        let res2 = res.clone();
        let mut ctx = Ctx::new();
        ctx.register_callback(move || {
            if res1.get() == 0 {
                res1.set(1);
            }
        });
        ctx.register_callback(move || {
            if res2.get() == 1 {
                res2.set(2);
            }
        });
        let component = ctx.generate_component().unwrap();

        generate_div().append_child(&component).unwrap();

        assert_eq!(res.get(), 2)
    }

    #[wasm_bindgen_test]
    fn cleanup() {
        let cleaned = Rc::new(Cell::new(false));

        let _cleaned = cleaned.clone();
        let mut ctx = Ctx::new();
        ctx.register_callback(|| move || _cleaned.set(true));
        let component = ctx.generate_component().unwrap();
        let div = generate_div();
        div.append_child(&component).unwrap();

        // remove it to trigger the cleanup
        div.remove();

        assert!(cleaned.get());
    }

    #[wasm_bindgen_test]
    fn multi_cleanup() {
        let res = Rc::new(Cell::new(0));

        let res1 = res.clone();
        let res2 = res.clone();
        let mut ctx = Ctx::new();
        ctx.register_callback(move || {
            if res1.get() == 0 {
                res1.set(1);
            }
        });

        ctx.register_callback(move || {
            if res2.get() == 1 {
                res2.set(2);
            }
        });
        let component = ctx.generate_component().unwrap();
        let div = generate_div();
        div.append_child(&component).unwrap();

        // remove it to trigger the cleanup
        div.remove();

        assert_eq!(res.get(), 2)
    }

    // Drop values

    #[wasm_bindgen_test]
    fn drop_values() {
        struct Value(Rc<Cell<bool>>);

        impl Drop for Value {
            fn drop(&mut self) {
                self.0.replace(true);
            }
        }

        let check = Rc::new(Cell::new(false));
        let val = Value(check.clone());
        let mut ctx = Ctx::new();
        ctx.register_value(val);
        let component = ctx.generate_component().unwrap();

        let div = generate_div();
        div.append_child(&component).unwrap();
        div.remove();

        assert!(check.get());
    }
}

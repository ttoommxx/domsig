use std::{
    any::{Any, TypeId},
    collections::HashMap,
    rc::Rc,
};

use wasm_bindgen::{
    JsValue,
    prelude::{ScopedClosure, wasm_bindgen},
};
use web_sys::{Element, HtmlElement, Node};

use crate::templates::{LifeCycleCallback, context_provider::ContextProvider};

//////////////////////////////////////////////////////////// Web component

#[wasm_bindgen(inline_js = r#"
export class HtmlLifecycle extends HTMLElement {
    #onconnect;
    #ondisconnect;
    #parent;

    constructor(onconnect, parent) {
        super();
        this.style.setProperty("display", "none", "important");
        this.setAttribute("role", "none");

        this.#onconnect = onconnect;
        this.#ondisconnect = null;
        this.#parent = parent;
    }

    connectedCallback() {
        if (this.#onconnect != null) {
            const _onconnect = this.#onconnect;
            this.#onconnect = null;
            this.#ondisconnect = _onconnect(this);
        }
    }

    disconnectedCallback() {
        if (this.#parent.isConnected) {
            // when not connected, we attach it back immediately
            this.#parent.appendChild(this);
        } else if (this.#ondisconnect != null) {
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
        parent: &Node,
    ) -> HtmlLifecycle;
}

//////////////////////////////////////////////////////////// Context

#[doc(hidden)]
pub struct Ctx {
    values: Vec<Box<dyn Any>>,
    callbacks: Vec<Box<dyn FnOnce() -> Option<Box<dyn FnOnce()>>>>,
    ctx_providers: HashMap<TypeId, Rc<dyn Any>>,
}

impl Ctx {
    /// Generate a new context
    pub fn new() -> Self {
        Self {
            values: Vec::new(),
            callbacks: Vec::new(),
            ctx_providers: HashMap::new(),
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

    /// Register a context provider
    pub(crate) fn register_ctx_provider<T: 'static>(&mut self, value: ContextProvider<T>) {
        self.ctx_providers
            .insert(TypeId::of::<T>(), Rc::new(value.0));
    }

    /// Take the context provider map out of ctx
    pub(crate) fn take_ctx_provider(&mut self) -> HashMap<TypeId, Rc<dyn Any>> {
        std::mem::take(&mut self.ctx_providers)
    }

    /// Attach ctx to the parent if not empty - otherwise consume and do nothing
    pub fn attach_to_parent(self, node: &Node) -> Result<(), JsValue> {
        if !self.values.is_empty() || !self.callbacks.is_empty() || !self.ctx_providers.is_empty() {
            self.generate_component(node)?;
        }
        Ok(())
    }

    /// Cosume the context and generate the component
    pub(crate) fn generate_component(self, node: &Node) -> Result<(), JsValue> {
        let Ctx {
            callbacks,
            values,
            ctx_providers,
        } = self;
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

        // TODO: attach callback here..

        let lifecycle = HtmlLifecycle::new(closure, node);
        node.append_child(&lifecycle)?;

        Ok(())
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

    struct ValueTestDrop(Rc<Cell<bool>>);

    impl Drop for ValueTestDrop {
        fn drop(&mut self) {
            self.0.replace(true);
        }
    }

    // Sync component

    #[wasm_bindgen_test]
    fn simple_component() {
        let div = generate_div();
        Ctx::new().generate_component(&div).unwrap();

        let js_plus: Element = div.first_child().unwrap().dyn_into().unwrap();
        assert_eq!(js_plus.tag_name(), "JRS-LIFECYCLE");
    }

    // Lifecycles

    #[wasm_bindgen_test]
    fn post_render() {
        let div = generate_div();
        let res = Rc::new(Cell::new(false));

        let _res = res.clone();
        let mut ctx = Ctx::new();
        ctx.register_callback(move || _res.set(true));
        ctx.generate_component(&div).unwrap();

        assert!(res.get());
    }

    #[wasm_bindgen_test]
    fn multi_ordered_post_render() {
        let div = generate_div();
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
        ctx.generate_component(&div).unwrap();

        assert_eq!(res.get(), 2)
    }

    #[wasm_bindgen_test]
    fn cleanup() {
        let div = generate_div();
        let cleaned = Rc::new(Cell::new(false));

        let _cleaned = cleaned.clone();
        let mut ctx = Ctx::new();
        ctx.register_callback(|| move || _cleaned.set(true));
        ctx.generate_component(&div).unwrap();

        // remove it to trigger the cleanup
        div.remove();

        assert!(cleaned.get());
    }

    #[wasm_bindgen_test]
    fn multi_cleanup() {
        let div = generate_div();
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
        ctx.generate_component(&div).unwrap();

        // remove it to trigger the cleanup
        div.remove();

        assert_eq!(res.get(), 2)
    }

    // Drop values

    #[wasm_bindgen_test]
    fn drop_values() {
        let div = generate_div();

        let check = Rc::new(Cell::new(false));
        let val = ValueTestDrop(check.clone());
        let mut ctx = Ctx::new();
        ctx.register_value(val);
        ctx.generate_component(&div).unwrap();

        div.remove();

        assert!(check.get());
    }

    // Resilience

    #[wasm_bindgen_test]
    fn resilience_remove_lifecycle() {
        let div = generate_div();

        let check = Rc::new(Cell::new(false));
        let val = ValueTestDrop(check.clone());
        let mut ctx = Ctx::new();
        ctx.register_value(val);
        ctx.generate_component(&div).unwrap();
        assert!(!check.get());

        // delete all children - it should come back up
        div.replace_children_with_node_0();
        assert!(!check.get());

        div.remove();
        assert!(check.get());
    }
}

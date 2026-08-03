use std::{
    any::{Any, TypeId},
    collections::HashMap,
    rc::Rc,
};

use wasm_bindgen::{
    JsCast, JsValue,
    prelude::{ScopedClosure, wasm_bindgen},
};
use web_sys::{Element, Event, HtmlElement, Node, js_sys::WeakRef};

use super::{resolve_ctx_provider, resolve_lifecycle_callback};
use crate::templates::ContextProvider;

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
    pub(crate) type HtmlLifecycle;

    #[wasm_bindgen(constructor, js_class = "HtmlLifecycle")]
    pub(crate) fn new(
        closure: ScopedClosure<
            'static,
            dyn FnMut(HtmlLifecycle) -> Option<ScopedClosure<'static, dyn FnMut(HtmlLifecycle)>>,
        >,
    ) -> HtmlLifecycle;
}

//////////////////////////////////////////////////////////// Context

pub(crate) type Callbacks = Vec<Box<dyn FnOnce() -> Option<Box<dyn FnOnce()>>>>;

#[doc(hidden)]
pub struct Ctx {
    values: Vec<Box<dyn Any>>,
    callbacks: Callbacks,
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

    /// Attach ctx to the parent if not empty - otherwise consume and do nothing
    pub fn attach_to_parent(self, node: &Node) -> Result<(), JsValue> {
        if !self.values.is_empty() || !self.callbacks.is_empty() || !self.ctx_providers.is_empty() {
            self.generate_component(node)?;
        }
        Ok(())
    }

    //////////////////////////////////////////////////////////// Register lifecycles

    /// Register a value to own and cleanup on disconnect.
    pub(crate) fn register_value(&mut self, value: impl Any) {
        self.values.push(Box::new(value));
    }

    /// Register a callback to run on DOM connect and its result on DOM disconnect (if present)
    pub(crate) fn register_lifecycle_callback<F>(&mut self, value: F)
    where
        F: FnOnce() -> Option<Box<dyn FnOnce()>> + 'static,
    {
        self.callbacks.push(Box::new(value));
    }

    /// Register a context provider
    pub(crate) fn register_ctx_provider<T: 'static>(&mut self, value: ContextProvider<T>) {
        self.ctx_providers
            .insert(TypeId::of::<T>(), Rc::new(value.0));
    }

    //////////////////////////////////////////////////////////// Helpers

    /// Register an event callback to an element.
    ///
    /// When the component disconnects we add a cleanup that removes the closure from the node.
    /// The closure is owned and dropped and so cleanuped up, and there is not risk of calling via an event.
    pub(crate) fn register_event_callback(
        &mut self,
        node: &Node,
        attr: &str,
        closure: ScopedClosure<'static, dyn FnMut(Event)>,
    ) -> Result<(), JsValue> {
        register_event_callback(&mut self.callbacks, node, attr, closure)
    }

    //////////////////////////////////////////////////////////// Generate a component with the lifecycles

    /// Cosume the context and generate the component
    pub(crate) fn generate_component(self, node: &Node) -> Result<(), JsValue> {
        let Ctx {
            mut callbacks,
            values,
            ctx_providers,
        } = self;

        // create the closure for context providers and attach it
        if !ctx_providers.is_empty() {
            let providers_closure = ScopedClosure::<dyn FnMut(_)>::own(move |event: Event| {
                let _ = resolve_ctx_provider(&ctx_providers, &event);
            });
            register_event_callback(&mut callbacks, node, "context_provider", providers_closure)?;
        }

        // This closure is passed to the element so that it can register actions
        let lifecycle_closure = ScopedClosure::once(move |_| {
            let res = resolve_lifecycle_callback(callbacks, values);
            Some(ScopedClosure::once(res))
        });

        // Generate the element and attach it
        let lifecycle_elem = HtmlLifecycle::new(lifecycle_closure);
        node.append_child(&lifecycle_elem)?;
        Ok(())
    }
}

/// Register an event callback to an element.
///
/// When the component disconnects we add a cleanup that removes the closure from the node.
/// The closure is owned and dropped and so cleanuped up, and there is not risk of calling via an event.
pub(crate) fn register_event_callback(
    callbacks: &mut Callbacks,
    node: &Node,
    attr: &str,
    closure: ScopedClosure<'static, dyn FnMut(Event)>,
) -> Result<(), JsValue> {
    // add event to the node
    node.add_event_listener_with_callback(attr, closure.as_ref().unchecked_ref())?;

    // register cleanup when the node detatches
    let weak_node = WeakRef::new(node);
    let attr = attr.to_string();
    callbacks.push(Box::new(move || {
        Some(Box::new(move || {
            let closure = closure.as_ref().unchecked_ref();
            if let Some(live_node) = weak_node.deref() {
                let res = live_node.remove_event_listener_with_callback(&attr, closure);
                debug_assert!(res.is_ok(), "Failed to remove callback");
            }
        }))
    }));

    Ok(())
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
        ctx.register_lifecycle_callback(move || {
            _res.set(true);
            None
        });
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
        ctx.register_lifecycle_callback(move || {
            if res1.get() == 0 {
                res1.set(1);
            }
            None
        });
        ctx.register_lifecycle_callback(move || {
            if res2.get() == 1 {
                res2.set(2);
            }
            None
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
        ctx.register_lifecycle_callback(|| Some(Box::new(move || _cleaned.set(true))));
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
        ctx.register_lifecycle_callback(move || {
            if res1.get() == 0 {
                res1.set(1);
            }
            None
        });

        ctx.register_lifecycle_callback(move || {
            if res2.get() == 1 {
                res2.set(2);
            }
            None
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
}

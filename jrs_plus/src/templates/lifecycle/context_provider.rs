use std::{
    any::{Any, TypeId},
    cell::{Cell, RefCell},
    rc::Rc,
};

use wasm_bindgen::JsValue;
use web_sys::{Element, Event, EventInit, Node};

use super::CtxProviders;
use crate::templates::{Ctx, ParseAttrExpr};

/// Context provider creates a seekable object
pub struct ContextProvider<T>(pub T);

thread_local! {
    /// This unique JavaScript identifier (object) is used to prevent the event from being triggered by the user
    static CTX_PROVIDER_POINTER: Cell<Option<Rc<dyn Any>>> = Cell::new(None);
    static CTX_PROVIDER_TYPEID: RefCell<TypeId> = RefCell::new(TypeId::of::<()>());
}

impl<T> ContextProvider<T>
where
    T: 'static,
{
    /// Find a state shared by the context provider
    pub fn find(node: &Node) -> Option<Rc<T>> {
        // reset the thread local variables
        CTX_PROVIDER_POINTER.replace(None);
        CTX_PROVIDER_TYPEID.replace(TypeId::of::<T>());

        // create a js event and dispatch it
        let init = EventInit::new();
        init.set_bubbles(true);
        let event = Event::new_with_event_init_dict("jrs-plus:context-provider", &init).ok()?;
        // we propagate from the parent to avoid the current node triggering its own context provider
        node.parent_node()?.dispatch_event(&event).ok()?;

        // read back the value
        if let Some(value) = CTX_PROVIDER_POINTER.take() {
            value.downcast::<T>().ok()
        } else {
            None
        }
    }
}

impl<T> ParseAttrExpr<ContextProvider<T>> for ContextProvider<T>
where
    T: 'static,
{
    fn adapt(self, _node: &Element, ctx: &mut Ctx) -> Result<(), JsValue> {
        ctx.register_ctx_provider(self);
        Ok(())
    }
}

/// Resolve the ctx provider by checking if the event has a compatible type.
///
/// If so, set the new value in the context event payload.
pub(crate) fn resolve_ctx_provider(map: &CtxProviders, event: &Event) -> Result<(), JsValue> {
    let value = CTX_PROVIDER_TYPEID.with_borrow(|type_id| map.get(type_id));
    if let Some(value) = value {
        CTX_PROVIDER_POINTER.replace(Some(value.clone()));
        // we are done, stop propagation so we don't continue further
        event.stop_propagation();
    }
    Ok(())
}

//////////////////////////////////////////////////////////// Tests

#[cfg(test)]
mod tests {
    use std::{cell::Cell, rc::Rc};

    use wasm_bindgen::JsCast;
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};
    use web_sys::{Event, HtmlElement, Node};

    use crate::{
        templates::{ContextProvider, Ref, html},
        utils::tests::{ValueTestDrop, generate_div},
    };

    wasm_bindgen_test_configure!(run_in_browser);

    // Context provider

    #[wasm_bindgen_test]
    fn drop_context_provider() {
        let (val, check) = ValueTestDrop::new();
        let ctx_provider = ContextProvider(val);
        let div = html!(<div ctx_provider></div>);
        let parent = generate_div();
        parent.append_child(&div).unwrap();
        assert!(!check.get());

        parent.remove();
        assert!(check.get());
    }

    #[wasm_bindgen_test]
    fn find_context_provider() {
        let provider = ContextProvider(42_i8);
        let _ref = Ref::new();
        let value = Rc::new(Cell::new(0_i8));
        let value_clone = value.clone();
        let div = html!(
            <div provider>
                <p {_ref.clone()} click={move |e: Event| {
                    let node: Node = e.current_target().unwrap().dyn_into().unwrap();
                    if let Some(ctx_prov) = ContextProvider::<i8>::find(&node) {
                        value_clone.set(*ctx_prov);
                    }
                }}>
                </p>
            </div>
        );
        generate_div().append_child(&div).unwrap();
        assert!(value.get() == 0);

        let elem: HtmlElement = _ref.get().unwrap().dyn_into().unwrap();
        elem.click();
        assert!(value.get() == 42);
    }

    #[wasm_bindgen_test]
    fn skip_self_context_provider() {
        let provider_self = ContextProvider(13_i8);
        let _ref = Ref::new();
        let value = Rc::new(Cell::new(0_i8));
        let value_clone = value.clone();
        let div = html!(
            <p provider_self {_ref.clone()} click={move |e: Event| {
                let node: Node = e.current_target().unwrap().dyn_into().unwrap();
                if let Some(ctx_prov) = ContextProvider::<i8>::find(&node) {
                    value_clone.set(*ctx_prov);
                }
            }}>
            </p>
        );
        generate_div().append_child(&div).unwrap();
        assert!(value.get() == 0);

        let elem: HtmlElement = _ref.get().unwrap().dyn_into().unwrap();
        elem.click();
        assert!(value.get() == 0);
    }

    #[wasm_bindgen_test]
    fn skip_different_type() {
        let provider = ContextProvider(42_i8);
        let other_provider = ContextProvider(13_u8);
        let _ref = Ref::new();
        let value = Rc::new(Cell::new(0_i8));
        let value_clone = value.clone();
        let div = html!(
            <div provider >
                <div other_provider >
                    <p {_ref.clone()} click={move |e: Event| {
                        let node: Node = e.current_target().unwrap().dyn_into().unwrap();
                        if let Some(ctx_prov) = ContextProvider::<i8>::find(&node) {
                            value_clone.set(*ctx_prov);
                        }
                    }}>
                    </p>
                </div>
            </div>
        );
        generate_div().append_child(&div).unwrap();
        assert!(value.get() == 0);

        let elem: HtmlElement = _ref.get().unwrap().dyn_into().unwrap();
        elem.click();
        assert!(value.get() == 42);
    }

    #[wasm_bindgen_test]
    fn block_same_type() {
        let provider = ContextProvider(42_i8);
        let other_provider = ContextProvider(13_i8);
        let _ref = Ref::new();
        let value = Rc::new(Cell::new(0_i8));
        let value_clone = value.clone();
        let div = html!(
            <div provider >
                <div other_provider >
                    <p {_ref.clone()} click={move |e: Event| {
                        let node: Node = e.current_target().unwrap().dyn_into().unwrap();
                        if let Some(ctx_prov) = ContextProvider::<i8>::find(&node) {
                            value_clone.set(*ctx_prov);
                        }
                    }}>
                    </p>
                </div>
            </div>
        );
        generate_div().append_child(&div).unwrap();
        assert!(value.get() == 0);

        let elem: HtmlElement = _ref.get().unwrap().dyn_into().unwrap();
        elem.click();
        assert!(value.get() == 13);
    }

    #[wasm_bindgen_test]
    fn not_found_ok() {
        let _ref = Ref::new();
        let value = Rc::new(Cell::new(Some(0_i8)));
        let value_clone = value.clone();
        let div = html!(
            <p {_ref.clone()} click={move |e: Event| {
                let node: Node = e.current_target().unwrap().dyn_into().unwrap();
                let ctx_prov = ContextProvider::<i8>::find(&node);
                let v = ctx_prov.map(|t| *t);
                value_clone.set(v);
            }}>
            </p>
        );
        generate_div().append_child(&div).unwrap();
        assert!(value.get() == Some(0));

        let elem: HtmlElement = _ref.get().unwrap().dyn_into().unwrap();
        elem.click();
        assert!(value.get() == None);
    }
}

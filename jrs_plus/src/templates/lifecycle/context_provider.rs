use std::{
    any::{Any, TypeId},
    cell::Cell,
    rc::Rc,
};

use wasm_bindgen::{JsCast, JsValue};
use web_sys::{
    CustomEvent, CustomEventInit, Element, Event, Node,
    js_sys::{Array, BigInt, Object},
};

use super::CtxProviders;
use crate::templates::{Ctx, ParseAttrExpr};

/// Context provider creates a seekable object
pub struct ContextProvider<T>(pub T);

/// This struct is pass as a pointer to an event so to communicate between the context provider holder and the current node
struct ContextEventPayload {
    ptr: Cell<Option<Rc<dyn Any>>>,
    type_id: TypeId,
}

thread_local! {
    /// This unique JavaScript identifier (object) is used to prevent the event from being triggered by the user
    static CONTEXT_PROVIDER_IDENTIFIER: Object = Object::new();
}

impl<T> ContextProvider<T>
where
    T: 'static,
{
    /// Find a state shared by the context provider
    pub fn find(node: &Node) -> Option<Rc<T>> {
        // this payload gets passed as a pointer
        let mut ctx_payload = ContextEventPayload {
            ptr: Cell::new(None),
            type_id: TypeId::of::<T>(),
        };
        // take a raw pointer, we are going to send that and read it back
        let raw_ptr = &mut ctx_payload as *mut ContextEventPayload as usize;
        let js_value = Array::of2(
            &CONTEXT_PROVIDER_IDENTIFIER.with(Clone::clone),
            &BigInt::from(raw_ptr),
        );

        // create a js event and dispatch it
        let init = CustomEventInit::new();
        init.set_detail(&js_value);
        init.set_bubbles(true);
        init.set_cancelable(true);
        let event = CustomEvent::new_with_event_init_dict("context_provider", &init).ok()?;
        // we propagate from the parent to avoid the current node triggering its own context provider
        node.parent_node()?.dispatch_event(&event).ok()?;

        // read back the value
        if let Some(value) = ctx_payload.ptr.into_inner() {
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
    let custom_event = event.clone().dyn_into::<CustomEvent>()?;
    let detail = custom_event.detail().dyn_into::<Array>()?;
    // identifier
    let ident = detail.at(0).dyn_into::<Object>()?;
    if ident != CONTEXT_PROVIDER_IDENTIFIER.with(Clone::clone) {
        return Ok(());
    }
    // ptr
    let ptr_bigint = detail.at(1).dyn_into::<BigInt>()?;
    let ptr_str = String::from(ptr_bigint.to_string(10)?);
    let Ok(ptr_usize) = ptr_str.parse::<usize>() else {
        return Err("Could not parse pointer from string".into());
    };
    let ctx_payload = unsafe { &mut *(ptr_usize as *mut ContextEventPayload) };
    // read the value from the mapping and set if match
    if let Some(value) = map.get(&ctx_payload.type_id) {
        ctx_payload.ptr.set(Some(value.clone()));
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

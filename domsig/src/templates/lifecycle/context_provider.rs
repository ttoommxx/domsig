use std::{
    any::{Any, TypeId},
    rc::Rc,
};

use wasm_bindgen::JsValue;
use web_sys::{CustomEvent, CustomEventInit, Element, Node};

use super::CtxProviders;
use crate::{
    templates::{Ctx, ParseAttrExpr},
    utils::__console_debug,
};

struct ContextPayload {
    data: Option<Rc<dyn Any>>,
    type_id: TypeId,
}

/// Context provider creates a seekable object
pub struct ContextProvider<T>(pub T);

impl<T> ContextProvider<T>
where
    T: 'static,
{
    /// Find a state shared by the context provider.
    pub fn find<F>(node: &Node, callback: F)
    where
        F: FnOnce(Option<&T>),
    {
        // we create a payload on the stack and pass around a pointer to it
        let mut payload = ContextPayload {
            data: None,
            type_id: TypeId::of::<T>(),
        };
        let ptr: *mut ContextPayload = &raw mut payload; // make a raw pointer and pass it around
        let address = ptr as usize;
        assert!(
            address == (address as f64 as usize),
            "Running in wasm64, request fix"
        ); // TODO: in case we ever move to wasm64, just split into two numbers
        let js_pointer = JsValue::from_f64(ptr as usize as f64);

        // create a js event and dispatch it
        let init = CustomEventInit::new();
        init.set_bubbles(true);
        init.set_detail(&js_pointer);
        let event = match CustomEvent::new_with_event_init_dict("domsig:context-provider", &init) {
            Ok(event) => event,
            Err(_e) => {
                __console_debug!(warn, "Failed to create event for context provider", _e);
                return;
            }
        };

        // we propagate from the parent to avoid the current node triggering its own context provider
        if let Some(parent) = node.parent_node() {
            let event_dispatch_res = parent.dispatch_event(&event);
            if let Err(_e) = event_dispatch_res {
                __console_debug!(warn, "Failed to dispatch event for context provider", _e);
                return;
            }
        };

        // read back the value
        if let Some(value) = payload.data.take() {
            let Ok(value) = value.downcast::<T>() else {
                __console_debug!(error, "Could not downcast value");
                return;
            };
            callback(Some(value.as_ref()));
        } else {
            callback(None);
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
pub(crate) fn resolve_ctx_provider(map: &CtxProviders, event: &CustomEvent) {
    // resolve the pointer
    let Some(address) = event.detail().as_f64() else {
        // this can happen if the event payload is broken by the user
        __console_debug!(warn, "Payload corrupted");
        return;
    };
    let address = address as usize;
    let payload = unsafe { &mut *(address as *mut ContextPayload) };

    if let Some(value) = map.get(&payload.type_id) {
        payload.data.replace(value.clone());
        // we are done, stop propagation so we don't continue further
        event.stop_propagation();
    }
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
        let div = html!(<div { ctx_provider }></div>);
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
            <div { provider }>
                <p {_ref.clone()} click={move |e: Event| {
                    let node: Node = e.current_target().unwrap().dyn_into().unwrap();
                    ContextProvider::<i8>::find(&node, |i| if let Some(i) = i { value_clone.set(*i) })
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
            <p { provider_self } { _ref.clone() } click={move |e: Event| {
                let node: Node = e.current_target().unwrap().dyn_into().unwrap();
                ContextProvider::<i8>::find(&node, |i| if let Some(i) = i { value_clone.set(*i) })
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
            <div { provider } >
                <div { other_provider } >
                    <p { _ref.clone() } click={move |e: Event| {
                        let node: Node = e.current_target().unwrap().dyn_into().unwrap();
                        ContextProvider::<i8>::find(&node, |i| if let Some(i) = i { value_clone.set(*i) });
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
            <div { provider } >
                <div { other_provider } >
                    <p {_ref.clone()} click={move |e: Event| {
                        let node: Node = e.current_target().unwrap().dyn_into().unwrap();
                        ContextProvider::<i8>::find(&node, |i| if let Some(i) = i { value_clone.set(*i) })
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
            <p { _ref.clone() } click={move |e: Event| {
                let node: Node = e.current_target().unwrap().dyn_into().unwrap();
                ContextProvider::<i8>::find(&node, |i| value_clone.set(i.map(|i| *i)))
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

use std::{
    any::{Any, TypeId},
    cell::Cell,
    collections::HashMap,
    rc::Rc,
};

use wasm_bindgen::{ JsCast, JsValue};
use web_sys::{
    CustomEvent, CustomEventInit, Element, Event, Node,
    js_sys::{Array, BigInt, Object},
};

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
pub(crate) fn resolve_ctx_provider(
    map: &HashMap<TypeId, Rc<dyn Any>>,
    event: &Event,
) -> Option<()> {
    let event = event.dyn_ref::<CustomEvent>()?;
    let detail = event.detail().dyn_into::<Array>().ok()?;
    // identifier
    let ident = detail.at(0).dyn_into::<Object>().ok()?;
    if ident != CONTEXT_PROVIDER_IDENTIFIER.with(Clone::clone) {
        return None;
    }
    // ptr
    let ptr_bigint = detail.at(1).dyn_into::<BigInt>().ok()?;
    let ptr_usize = ptr_bigint.as_string()?.parse::<usize>().ok()?;
    let ctx_payload = unsafe { &mut *(ptr_usize as *mut ContextEventPayload) };
    // read the value from the mapping and set if match
    if let Some(value) = map.get(&ctx_payload.type_id) {
        ctx_payload.ptr.set(Some(value.clone()));
        event.stop_propagation();
    }
    None
}

// TODO: make tests and export Context Provider

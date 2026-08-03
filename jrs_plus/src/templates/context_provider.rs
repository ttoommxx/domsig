use std::{
    any::{Any, TypeId},
    cell::Cell,
    rc::Rc,
};

use wasm_bindgen::JsValue;
use web_sys::{
    CustomEvent, CustomEventInit, Element, Node,
    js_sys::{Array, BigInt, Object},
};

use crate::templates::{Ctx, ParseAttr, ParseAttrExpr};

pub struct ContextProvider<T>(pub T);

struct ContextEventPayload {
    ptr: Cell<Option<Rc<dyn Any>>>,
    type_id: TypeId,
}

thread_local! {
    // This identifier is used to prevent the event from being triggered by the user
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

impl<T> ParseAttrExpr for ContextProvider<T>
where
    T: 'static,
{
    fn adapt(self, _node: &Element, ctx: &mut Ctx) -> Result<(), JsValue> {
        ctx.register_ctx_provider(self);
        Ok(())
    }
}

/// Create a callback on node that can response to a "context_provider" event
pub(crate) fn attach_ctx_provider_callback(node: &Node, ctx: &mut Ctx) -> Result<(), JsValue> {
    let map = ctx.take_ctx_provider();
    let callback = move |event: CustomEvent| {
        let detail: Array = event.detail().into();
        // identifier
        let ident: Object = detail.at(0).into();
        if ident != CONTEXT_PROVIDER_IDENTIFIER.with(Clone::clone) {
            return;
        }
        // ptr
        let ptr_bigint: BigInt = detail.at(1).into();
        let ptr = ptr_bigint.as_string().unwrap().parse::<usize>().unwrap();
        let ctx_payload = unsafe { &mut *(ptr as *mut ContextEventPayload) };
        // read the value from the mapping and set if match
        let type_id = ctx_payload.type_id;
        if let Some(value) = map.get(&type_id) {
            ctx_payload.ptr.set(Some(value.clone()));
            event.stop_propagation();
        }
    };
    // ParseAttr::adapt(callback, node, "context_provider", ctx)
    Ok(())
}

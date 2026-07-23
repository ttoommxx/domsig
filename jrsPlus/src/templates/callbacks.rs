use std::any::type_name;

use wasm_bindgen::{
    JsCast, JsValue,
    prelude::{Closure, ScopedClosure},
};
use web_sys::{Element, Event, Node, console, js_sys::WeakRef};

use crate::templates::{Ctx, ParseAttrCtx};

/// When the component disconnects we add a cleanup that removes the closure from the node.
/// The closure is owned and dropped and so cleanuped up, and there is not risk of calling via an event.
fn register_closure_cleanup(
    ctx: &Ctx,
    node: &Node,
    attr: &str,
    closure: ScopedClosure<'static, dyn FnMut(Event) + 'static>,
) {
    let node = WeakRef::new(node);
    let attr = attr.to_string();
    ctx.register_callback(move || {
        move || {
            let closure = closure.as_ref().unchecked_ref();
            if let Some(node) = node.deref() {
                let res = node.remove_event_listener_with_callback(&attr, closure);
                if let Err(e) = res {
                    console::error_1(&e);
                };
            }
        }
    });
}

struct EvenListenerInput<T>(T);

impl<F, T> ParseAttrCtx<EvenListenerInput<T>> for F
where
    F: FnMut(T) + 'static,
    T: JsCast,
{
    fn adapt(mut self, node: &Element, attr: &str, ctx: &mut Ctx) -> Result<(), JsValue> {
        let closure = Closure::own(move |event: Event| match event.dyn_into::<T>() {
            Ok(sub_event) => self(sub_event),
            Err(err) => console::error_2(
                &format!("Event does not match type {}", type_name::<T>()).into(),
                &err,
            ),
        });

        node.add_event_listener_with_callback(attr, closure.as_ref().unchecked_ref())?;

        register_closure_cleanup(ctx, node, attr, closure);
        Ok(())
    }
}

struct EvenListenerNoInput;

impl<F> ParseAttrCtx<EvenListenerNoInput> for F
where
    F: FnMut() + 'static,
{
    fn adapt(mut self, node: &Element, attr: &str, ctx: &mut Ctx) -> Result<(), JsValue> {
        let closure = Closure::own(move |_: Event| self());

        node.add_event_listener_with_callback(attr, closure.as_ref().unchecked_ref())?;

        register_closure_cleanup(ctx, node, attr, closure);
        Ok(())
    }
}

//////////////////////////////////////////////////////////// Tests

#[cfg(test)]
mod tests {
    use std::{
        cell::{Cell, RefCell},
        ops::AddAssign,
        rc::Rc,
    };

    use wasm_bindgen::JsCast;
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};
    use web_sys::{HtmlElement, HtmlFormElement};

    use crate::templates::{Ctx, html};

    wasm_bindgen_test_configure!(run_in_browser);

    // Events / callbacks

    #[wasm_bindgen_test]
    fn event_single() {
        let is_clicked = Rc::new(Cell::new(false));
        let is_clicked_clone = is_clicked.clone();
        let ctx = &mut Ctx::new();
        let frag = html!(ctx => <div click={move |_: web_sys::PointerEvent| {
            is_clicked_clone.set(true);
        } }></div>);
        let child: HtmlElement = frag.first_child().unwrap().dyn_into().unwrap();
        child.click();
        assert!(is_clicked.get());
    }

    #[wasm_bindgen_test]
    fn event_multi() {
        let ev = Rc::new(RefCell::new(0));
        let ev_click = ev.clone();
        let ev_focus = ev.clone();
        let callback = move || ev_click.borrow_mut().add_assign(1 as i32);
        let ctx = &mut Ctx::new();
        let frag = html!(ctx => <form
            click={callback}
            reset={move || ev_focus.borrow_mut().add_assign(1_i32)}
        />);

        let node: HtmlFormElement = frag.first_child().unwrap().dyn_into().unwrap();
        node.click();
        node.reset();

        assert_eq!(*ev.borrow(), 2);
    }
}

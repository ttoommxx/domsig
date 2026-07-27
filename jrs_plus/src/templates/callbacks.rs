use std::any::type_name;

use wasm_bindgen::{
    JsCast, JsValue,
    prelude::{Closure, ScopedClosure},
};
use web_sys::{Element, Event, Node, console, js_sys::WeakRef};

use crate::templates::{Ctx, ParseAttr};

/// When the component disconnects we add a cleanup that removes the closure from the node.
/// The closure is owned and dropped and so cleanuped up, and there is not risk of calling via an event.
fn register_closure_cleanup(
    ctx: &mut Ctx,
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

pub struct EvenListenerInput<const HAS_INPUT: bool, T>(T);

impl<F, T> ParseAttr<EvenListenerInput<true, T>> for F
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

impl<F> ParseAttr<EvenListenerInput<false, ()>> for F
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
    use std::{cell::Cell, rc::Rc};

    use wasm_bindgen::JsCast;
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};
    use web_sys::{HtmlElement, HtmlFormElement};

    use crate::templates::html;

    wasm_bindgen_test_configure!(run_in_browser);

    // Events / callbacks

    #[wasm_bindgen_test]
    fn event_single() {
        let is_clicked = Rc::new(Cell::new(false));
        let is_clicked_clone = is_clicked.clone();
        let frag = html!(<div click={move |_: web_sys::PointerEvent| {
            is_clicked_clone.set(true);
        } }></div>);
        let child: HtmlElement = frag.first_child().unwrap().dyn_into().unwrap();
        child.click();
        assert!(is_clicked.get());
    }

    #[wasm_bindgen_test]
    fn event_multi() {
        let ev = Rc::new(Cell::new(0));
        let ev_click = ev.clone();
        let ev_focus = ev.clone();
        let callback = move || ev_click.update(|t| t + 1);
        let frag = html!(<form
            click = callback
            reset = { move || ev_focus.update(|t| t+1) }
        />);

        let node: HtmlFormElement = frag.first_child().unwrap().dyn_into().unwrap();
        node.click();
        node.reset();

        assert_eq!(ev.get(), 2);
    }
}

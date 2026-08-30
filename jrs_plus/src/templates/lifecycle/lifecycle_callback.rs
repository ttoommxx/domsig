use wasm_bindgen::{JsCast, JsValue, prelude::ScopedClosure};
use web_sys::{Element, Event, Node, js_sys::WeakRef};

use super::{Callbacks, HtmlLifecycle, Values};
use crate::{
    __console_debug,
    signals::{AsyncSignal, SyncSignal},
    templates::{Ctx, ParseAttrExpr},
};

//////////////////////////////////////////////////////////// LifeCycle
///
///  These elements get registered within a node, and follow the lifecycle of the node itself.

impl<I, F> ParseAttrExpr<SyncSignal<I, F, ()>> for SyncSignal<I, F, ()>
where
    I: 'static,
    F: 'static,
{
    fn adapt(self, _node: &Element, ctx: &mut Ctx) -> Result<(), JsValue> {
        ctx.register_value(self.0);
        Ok(())
    }
}

impl<I, F> ParseAttrExpr<AsyncSignal<I, F, ()>> for AsyncSignal<I, F, ()>
where
    I: 'static,
    F: 'static,
{
    fn adapt(self, _node: &Element, ctx: &mut Ctx) -> Result<(), JsValue> {
        ctx.register_value(self.0);
        Ok(())
    }
}

impl<F, R> ParseAttrExpr<(F, R)> for F
where
    F: FnOnce() -> R + 'static,
    R: FnOnce() + 'static,
{
    fn adapt(self, _node: &Element, ctx: &mut Ctx) -> Result<(), JsValue> {
        let callback = || Some(Box::new(self()) as Box<dyn FnOnce()>);
        ctx.register_lifecycle_callback(callback);
        Ok(())
    }
}

impl<F> ParseAttrExpr<(F,)> for F
where
    F: FnOnce() + 'static,
{
    fn adapt(self, _node: &Element, ctx: &mut Ctx) -> Result<(), JsValue> {
        let callback = || {
            self();
            None
        };
        ctx.register_lifecycle_callback(callback);
        Ok(())
    }
}

/// Resolve the lifecycle callback by evaluating the current functions and collecting the disconnected callbacks.
pub(crate) fn resolve_lifecycle_callback(
    callbacks: Callbacks,
    values: Values,
) -> impl FnOnce(HtmlLifecycle) {
    // run callbacks
    let disconnect_callbacks: Vec<Box<dyn FnOnce()>> = callbacks
        .into_iter()
        .flat_map(|post_render| post_render())
        .collect();

    // create a return value, this will take care of freeing owned values and run cleanupsd
    move |_: HtmlLifecycle| {
        // run cleanups
        for callback in disconnect_callbacks {
            callback();
        }
        // drop owned values
        drop(values);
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
                if let Err(_e) = live_node.remove_event_listener_with_callback(&attr, closure) {
                    __console_debug!(error, "Failed to remove callback", _e);
                }
            }
        }))
    }));
    Ok(())
}

//////////////////////////////////////////////////////////// Tests

#[cfg(test)]
mod tests {
    use std::{cell::Cell, rc::Rc};

    use wasm_bindgen::JsCast;
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};
    use web_sys::HtmlElement;

    use crate::{
        signals::signal,
        templates::{Ref, html},
        utils::tests::generate_div,
    };

    wasm_bindgen_test_configure!(run_in_browser);

    #[wasm_bindgen_test]
    fn lifecycle_signal() {
        let counter = Rc::new(Cell::new(0));
        let signal = signal!(0 => |i| i);

        let counter_clone = counter.clone();
        let child_signal = signal!(|_| counter_clone.update(|t| t + 1), signal);
        let div = generate_div();
        div.append_child(html!(<div { child_signal }></div>).as_ref())
            .unwrap();

        // run once at the start, and again now
        signal.run(1);
        assert_eq!(counter.get(), 2);

        // we delete div, and so the child signal should drop and not update the counter
        div.remove();
        signal.run(2);
        assert_eq!(counter.get(), 2)
    }

    #[wasm_bindgen_test]
    fn lifecycle_callback() {
        let counter = Rc::new(Cell::new(0));
        let counter_clone = counter.clone();

        let callback = move || {
            counter_clone.update(|t| t + 1);
            move || counter_clone.update(|t| t + 1)
        };
        let div = generate_div();
        div.append_child(html!(<img { callback } />).as_ref())
            .unwrap();

        // run once that it has attached
        assert_eq!(counter.get(), 1);

        // we delete div, and so the disconnected callback should run again
        div.remove();
        assert_eq!(counter.get(), 2)
    }

    #[wasm_bindgen_test]
    fn void_elements() {
        // test that ctx works with void elements (we are adding an element inside a node)
        let trigger = Rc::new(Cell::new(false));
        let _ref = Ref::new();

        let trigger_clone = trigger.clone();
        let ref_clone = _ref.clone();
        let _ = html!(<img alt="test" click = { move || trigger_clone.set(true) } { ref_clone } />);
        let node = _ref.get().unwrap();
        node.dyn_ref::<HtmlElement>().unwrap().click();

        assert!(trigger.get());
    }
}

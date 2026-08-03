use wasm_bindgen::JsValue;
use web_sys::Element;

use crate::{
    signals::Signal,
    templates::{Ctx, ParseAttrExpr},
};

//////////////////////////////////////////////////////////// Callbacks traits for lifecycle
///
/// We use trait to convert () to None and a closure to a Box<dyn FnOnce()> at compile time.

/// LifeCycleCallback is a trait used to identify if
/// the resut of a life cycle callback is a closure ( FnOnce() ) or nothing ( () ).
pub(crate) trait LifeCycleCallback {
    fn adapt(self) -> Option<Box<dyn FnOnce()>>;
}

impl LifeCycleCallback for () {
    fn adapt(self) -> Option<Box<dyn FnOnce()>> {
        None
    }
}

impl<F> LifeCycleCallback for F
where
    F: FnOnce() + 'static,
{
    fn adapt(self) -> Option<Box<dyn FnOnce()>> {
        Some(Box::new(self))
    }
}

//////////////////////////////////////////////////////////// LifeCycle
///
///  These elements get registered within a node, and follow the lifecycle of the node itself.

impl<I, F, T> ParseAttrExpr for Signal<I, F, (), T>
where
    I: 'static,
    F: 'static,
    T: 'static,
{
    fn adapt(self, _node: &Element, ctx: &mut Ctx) -> Result<(), JsValue> {
        ctx.register_value(self.0);
        Ok(())
    }
}

impl<F, R> ParseAttrExpr for F
where
    F: FnOnce() -> R + 'static,
    R: LifeCycleCallback,
{
    fn adapt(self, _node: &web_sys::Element, ctx: &mut Ctx) -> Result<(), JsValue> {
        ctx.register_callback(self);
        Ok(())
    }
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
        div.append_child(html!(<div child_signal></div>).as_ref())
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
        let _ = html!(<img alt="test" click = { move || trigger_clone.set(true) } ref_clone />);
        let node = _ref.get().unwrap();
        node.dyn_ref::<HtmlElement>().unwrap().click();

        assert!(trigger.get());
    }
}

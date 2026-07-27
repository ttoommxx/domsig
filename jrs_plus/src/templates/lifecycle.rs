use wasm_bindgen::JsValue;
use web_sys::Node;

use crate::{
    signals::Signal,
    templates::{Ctx, ParseNode, component::LifeCycleCallback},
};

//////////////////////////////////////////////////////////// LifeCycle

pub struct LifeCycle<E>(pub E);

impl<I, F, R, T> ParseNode for LifeCycle<Signal<I, F, R, T>>
where
    I: 'static,
    F: 'static,
    R: 'static,
    T: 'static,
{
    fn adapt(self, _node: &Node, ctx: &mut Ctx) -> Result<(), JsValue> {
        ctx.register_value(self.0);
        Ok(())
    }
}

impl<F, R> ParseNode for LifeCycle<F>
where
    F: FnOnce() -> R + 'static,
    R: LifeCycleCallback,
{
    fn adapt(self, _node: &Node, ctx: &mut Ctx) -> Result<(), JsValue> {
        ctx.register_callback(self.0);
        Ok(())
    }
}

//////////////////////////////////////////////////////////// Tests

#[cfg(test)]
mod tests {
    use std::{cell::Cell, rc::Rc};

    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

    use crate::{
        signals::signal,
        templates::{LifeCycle, html},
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
        div.append_child(html!({ LifeCycle(child_signal) }).as_ref())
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
        div.append_child(html!({ LifeCycle(callback) }).as_ref())
            .unwrap();

        // run once that it has attached
        assert_eq!(counter.get(), 1);

        // we delete div, and so the disconnected callback should run again
        div.remove();
        assert_eq!(counter.get(), 2)
    }
}

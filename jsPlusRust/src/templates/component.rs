use std::{any::Any, cell::RefCell};

use wasm_bindgen::prelude::ScopedClosure;
use web_sys::console;

use crate::{
    templates::{JsHtmlConnect, ParseNode, try_html},
    utils::Task,
};

//////////////////////////////////////////////////////////// Infer sync and async
///
/// This trait implementation is used to infer FnOnce() or AsyncFnOnce() and return the correct type:
/// empty for FnOnce() and a task for AsyncFnOnce()

trait InferFunction<R> {
    fn run(self) -> R;
}

impl<F, N> InferFunction<JsHtmlConnect> for F
where
    F: FnOnce(&Ctx) -> N,
    N: ParseNode + 'static,
{
    fn run(self) -> JsHtmlConnect {
        let ctx = Ctx::new();
        let value = self(&ctx);
        ctx.generate_component(value)
    }
}

impl<'a, F, N> InferFunction<Task<'a, JsHtmlConnect>> for F
where
    F: AsyncFnOnce(&Ctx) -> N + 'a,
    N: ParseNode + 'static,
{
    fn run(self) -> Task<'a, JsHtmlConnect> {
        Box::pin(async move {
            let ctx = Ctx::new();
            let value = self(&ctx).await;
            ctx.generate_component(value)
        })
    }
}

//////////////////////////////////////////////////////////// Callbacks traits
///
/// We use trait to convert () to None and a closure to a Box<dyn FnOnce()> at compile time.

/// LifeCycleCallback is a trait used to identify if
/// the resut of a life cycle callback is a closure ( FnOnce() ) or nothing ( () ).
trait LifeCycleCallback {
    fn adapt(self) -> Option<Box<dyn FnOnce()>>;
}

impl LifeCycleCallback for () {
    fn adapt(self) -> Option<Box<dyn FnOnce()>> {
        None
    }
}

impl<F: FnOnce() + 'static> LifeCycleCallback for F {
    fn adapt(self) -> Option<Box<dyn FnOnce()>> {
        Some(Box::new(self))
    }
}

//////////////////////////////////////////////////////////// Context

pub struct Ctx {
    values: RefCell<Vec<Box<dyn Any>>>,
    callbacks: RefCell<Vec<Box<dyn FnOnce() -> Option<Box<dyn FnOnce()>>>>>,
}

impl Ctx {
    /// Generate a new context
    pub(crate) fn new() -> Self {
        Self {
            values: RefCell::new(Vec::new()),
            callbacks: RefCell::new(Vec::new()),
        }
    }

    /// Entry point
    ///
    /// Generate component. This method accepts both sync and async functions.
    ///
    #[allow(private_bounds)]
    pub fn run<F, O>(context_fun: F) -> O
    where
        F: InferFunction<O>,
    {
        InferFunction::run(context_fun)
    }

    /// Register a value to own and cleanup on disconnect.
    pub fn register_value(&self, value: impl Any) {
        self.values.borrow_mut().push(Box::new(value));
    }

    /// Register a callback that will run after the element is connected to the document.
    #[allow(private_bounds)]
    pub fn register_callback<F, R>(&self, callback: F)
    where
        F: FnOnce() -> R + 'static,
        R: LifeCycleCallback,
    {
        let callback = Box::new(move || LifeCycleCallback::adapt(callback()));
        self.callbacks.borrow_mut().push(callback);
    }

    /// Cosume the context and a templateable value and generate the component
    fn generate_component<N>(self, value: N) -> JsHtmlConnect
    where
        N: ParseNode + 'static,
    {
        let closure = ScopedClosure::once(move |elem_connect: JsHtmlConnect| {
            let Ctx { callbacks, values } = self;

            // template element and attach it
            let res = try_html!(value).and_then(|n| elem_connect.append_child(&n));
            if let Err(err) = res {
                console::error_1(&err);
            }

            // run callbacks
            let disconnect_callbacks: Vec<Box<dyn FnOnce()>> = callbacks
                .into_inner()
                .into_iter()
                .flat_map(|post_render| post_render())
                .collect();

            // create a return value, this will take care of freeing owned values and run cleanupsd
            Some(ScopedClosure::once(move |_: JsHtmlConnect| {
                // run cleanups
                for callback in disconnect_callbacks {
                    callback();
                }

                // drop owned values
                drop(values);
            }))
        });
        JsHtmlConnect::new(closure)
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, rc::Rc};

    use wasm_bindgen::JsCast;
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};
    use web_sys::Element;

    use crate::{
        templates::{Ctx, html},
        utils::tests::generate_div,
    };

    wasm_bindgen_test_configure!(run_in_browser);

    // Sync component

    #[wasm_bindgen_test]
    fn simple_component() {
        let component = Ctx::run(|_: &Ctx| html!(<p>"ciao ciao"</p>));
        let div = generate_div();
        div.append_child(&component).unwrap();

        let js_plus: Element = div.first_child().unwrap().dyn_into().unwrap();
        assert_eq!(js_plus.tag_name(), "JSPLUS-CONNECT");

        let child: Element = js_plus.first_child().unwrap().dyn_into().unwrap();
        assert_eq!(child.tag_name(), "P");
        assert_eq!(child.text_content().as_deref(), Some("ciao ciao"));
    }

    #[wasm_bindgen_test]
    fn nested_component() {
        let component = Ctx::run(|_: &Ctx| Ctx::run(|_: &Ctx| html!(<p>"ciao ciao"</p>)));
        let div = generate_div();
        div.append_child(&component).unwrap();

        let js_plus: Element = div.first_child().unwrap().dyn_into().unwrap();
        assert_eq!(js_plus.tag_name(), "JSPLUS-CONNECT");

        // check one more child
        let js_plus: Element = js_plus.first_child().unwrap().dyn_into().unwrap();
        assert_eq!(js_plus.tag_name(), "JSPLUS-CONNECT");

        let child: Element = js_plus.first_child().unwrap().dyn_into().unwrap();
        assert_eq!(child.tag_name(), "P");
        assert_eq!(child.text_content().as_deref(), Some("ciao ciao"));
    }

    // Async component

    #[wasm_bindgen_test]
    async fn async_component() {
        let component = Ctx::run(async |_: &Ctx| html!(<div>"well.."</div>)).await;
        let div = generate_div();
        div.append_child(&component).unwrap();

        let js_plus: Element = div.first_child().unwrap().dyn_into().unwrap();
        assert_eq!(js_plus.tag_name(), "JSPLUS-CONNECT");

        let child: Element = js_plus.first_child().unwrap().dyn_into().unwrap();
        assert_eq!(child.tag_name(), "DIV");
        assert_eq!(child.text_content().as_deref(), Some("well.."));
    }

    // Lifecycles

    #[wasm_bindgen_test]
    fn post_render() {
        let res = Rc::new(RefCell::new(false));

        let _res = res.clone();
        let component = Ctx::run(|ctx: &Ctx| {
            ctx.register_callback(move || {
                _res.replace(true);
            });
        });

        generate_div().append_child(&component).unwrap();

        assert!(*res.borrow());
    }

    #[wasm_bindgen_test]
    fn multi_ordered_post_render() {
        let res = Rc::new(RefCell::new(0));

        let res1 = res.clone();
        let res2 = res.clone();
        let component = Ctx::run(|ctx: &Ctx| {
            ctx.register_callback(move || {
                let mut v = res1.borrow_mut();
                if *v == 0 {
                    *v = 1;
                }
            });
            ctx.register_callback(move || {
                let mut v = res2.borrow_mut();
                if *v == 1 {
                    *v = 2;
                }
            });
        });

        generate_div().append_child(&component).unwrap();

        assert_eq!(*res.borrow(), 2)
    }

    #[wasm_bindgen_test]
    fn cleanup() {
        let cleaned = Rc::new(RefCell::new(false));

        let _cleaned = cleaned.clone();
        let component = Ctx::run(|ctx: &Ctx| {
            ctx.register_callback(|| {
                move || {
                    *_cleaned.borrow_mut() = true;
                }
            });
        });

        let div = generate_div();
        div.append_child(&component).unwrap();

        // remove it to trigger the cleanup
        div.remove();

        assert!(*cleaned.borrow());
    }

    #[wasm_bindgen_test]
    fn multi_cleanup() {
        let res = Rc::new(RefCell::new(0));

        let res1 = res.clone();
        let res2 = res.clone();
        let component = Ctx::run(|ctx: &Ctx| {
            ctx.register_callback(move || {
                let mut v = res1.borrow_mut();
                if *v == 0 {
                    *v = 1;
                }
            });

            ctx.register_callback(move || {
                let mut v = res2.borrow_mut();
                if *v == 1 {
                    *v = 2;
                }
            });
        });

        let div = generate_div();
        div.append_child(&component).unwrap();

        // remove it to trigger the cleanup
        div.remove();

        assert_eq!(*res.borrow(), 2)
    }

    // Drop values

    #[wasm_bindgen_test]
    fn drop_values() {
        struct Value(Rc<RefCell<bool>>);

        impl Drop for Value {
            fn drop(&mut self) {
                self.0.replace(true);
            }
        }

        let check = Rc::new(RefCell::new(false));
        let val = Value(check.clone());

        let component = Ctx::run(move |ctx: &Ctx| {
            ctx.register_value(val);
        });

        let div = generate_div();
        div.append_child(&component).unwrap();
        div.remove();

        assert!(*check.borrow());
    }
}

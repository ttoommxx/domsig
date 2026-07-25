use std::{any::Any, cell::RefCell};

use wasm_bindgen::{
    JsValue,
    prelude::{ScopedClosure, wasm_bindgen},
};
use web_sys::{Element, HtmlElement, Node};

use crate::templates::{ParseNode, try_html};

//////////////////////////////////////////////////////////// Web component

#[wasm_bindgen(inline_js = r#"
export class JsHtmlConnect extends HTMLElement {
    #onconnect;
    #ondisconnect;

    constructor(onconnect) {
        super();
        this.style.setProperty("display", "contents", "important");
        this.setAttribute("role", "none");

        this.#onconnect = onconnect;
        this.#ondisconnect = null;
    }

    connectedCallback() {
        if (this.#onconnect != null) {
            const _onconnect = this.#onconnect;
            this.#onconnect = null;
            this.#ondisconnect = _onconnect(this);
        }
    }

    disconnectedCallback() {
        if (this.#ondisconnect != null) {
            const _ondisconnect = this.#ondisconnect;
            this.#ondisconnect = null;
            _ondisconnect(this);
        }
    }
}

customElements.define("jrs-plus-connect", JsHtmlConnect);
"#)]
extern "C" {
    #[wasm_bindgen(
        extends = HtmlElement,
        extends = Element,
        extends = Node,
        js_name = "JsHtmlConnect"
    )]
    pub type JsHtmlConnect;

    #[wasm_bindgen(constructor, js_class = "JsHtmlConnect")]
    pub(crate) fn new(
        closure: ScopedClosure<
            'static,
            dyn FnMut(JsHtmlConnect) -> Option<ScopedClosure<'static, dyn FnMut(JsHtmlConnect)>>,
        >,
    ) -> JsHtmlConnect;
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

impl<F> LifeCycleCallback for F
where
    F: FnOnce() + 'static,
{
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
    /// Entry point
    ///
    /// Generate component. This method accepts both sync and async functions.
    #[allow(private_interfaces)]
    pub fn run<F, N>(context_fun: F) -> JsHtmlConnect
    where
        F: FnOnce(&Ctx) -> N,
        N: ParseNode,
    {
        Ctx::try_run(context_fun).expect("Context failed to run")
    }

    /// Entry point (async)
    ///
    /// Generate component. This method accepts both sync and async functions.
    #[allow(private_interfaces)]
    pub async fn async_run<F, N>(context_fun: F) -> JsHtmlConnect
    where
        F: AsyncFnOnce(&Ctx) -> N,
        N: ParseNode,
    {
        Ctx::try_async_run(context_fun)
            .await
            .expect("Context failed to run")
    }

    /// Entry point (try)
    #[allow(private_interfaces)]
    pub fn try_run<F, N>(context_fun: F) -> Result<JsHtmlConnect, JsValue>
    where
        F: FnOnce(&Ctx) -> N,
        N: ParseNode,
    {
        let ctx = Ctx::new();
        let value = context_fun(&ctx);
        ctx.generate_component(value)
    }

    /// Entry point (try + async)
    #[allow(private_interfaces)]
    pub async fn try_async_run<F, N>(context_fun: F) -> Result<JsHtmlConnect, JsValue>
    where
        F: AsyncFnOnce(&Ctx) -> N,
        N: ParseNode,
    {
        let ctx = Ctx::new();
        let value = context_fun(&ctx).await;
        ctx.generate_component(value)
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

    /// Generate a new context
    pub(crate) fn new() -> Self {
        Self {
            values: RefCell::new(Vec::new()),
            callbacks: RefCell::new(Vec::new()),
        }
    }

    /// Cosume the context and a templateable value and generate the component
    fn generate_component<N>(self, value: N) -> Result<JsHtmlConnect, JsValue>
    where
        N: ParseNode,
    {
        let Ctx { callbacks, values } = self;

        let closure = ScopedClosure::once(move |_| {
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
        let elem = JsHtmlConnect::new(closure);

        // evaluate the element and append
        let res = try_html!(value)?;
        elem.append_child(&res)?;

        Ok(elem)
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
        let component = Ctx::run(|_| html!(<p>"ciao ciao"</p>));
        let div = generate_div();
        div.append_child(&component).unwrap();

        let js_plus: Element = div.first_child().unwrap().dyn_into().unwrap();
        assert_eq!(js_plus.tag_name(), "JRS-PLUS-CONNECT");

        let child: Element = js_plus.first_child().unwrap().dyn_into().unwrap();
        assert_eq!(child.tag_name(), "P");
        assert_eq!(child.text_content().as_deref(), Some("ciao ciao"));
    }

    #[wasm_bindgen_test]
    fn nested_component() {
        let component = Ctx::run(|_| Ctx::run(|_| html!(<p>"ciao ciao"</p>)));
        let div = generate_div();
        div.append_child(&component).unwrap();

        let js_plus: Element = div.first_child().unwrap().dyn_into().unwrap();
        assert_eq!(js_plus.tag_name(), "JRS-PLUS-CONNECT");

        // check one more child
        let js_plus: Element = js_plus.first_child().unwrap().dyn_into().unwrap();
        assert_eq!(js_plus.tag_name(), "JRS-PLUS-CONNECT");

        let child: Element = js_plus.first_child().unwrap().dyn_into().unwrap();
        assert_eq!(child.tag_name(), "P");
        assert_eq!(child.text_content().as_deref(), Some("ciao ciao"));
    }

    // Async component

    #[wasm_bindgen_test]
    async fn async_component() {
        let component = Ctx::async_run(async |_| html!(<div>"well.."</div>)).await;
        let div = generate_div();
        div.append_child(&component).unwrap();

        let js_plus: Element = div.first_child().unwrap().dyn_into().unwrap();
        assert_eq!(js_plus.tag_name(), "JRS-PLUS-CONNECT");

        let child: Element = js_plus.first_child().unwrap().dyn_into().unwrap();
        assert_eq!(child.tag_name(), "DIV");
        assert_eq!(child.text_content().as_deref(), Some("well.."));
    }

    // Lifecycles

    #[wasm_bindgen_test]
    fn post_render() {
        let res = Rc::new(RefCell::new(false));

        let _res = res.clone();
        let component = Ctx::run(|ctx| {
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
        let component = Ctx::run(|ctx| {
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
        let component = Ctx::run(|ctx| {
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
        let component = Ctx::run(|ctx| {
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

        let component = Ctx::run(move |ctx| {
            ctx.register_value(val);
        });

        let div = generate_div();
        div.append_child(&component).unwrap();
        div.remove();

        assert!(*check.borrow());
    }
}

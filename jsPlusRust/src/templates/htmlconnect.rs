use futures::future::BoxFuture;
use wasm_bindgen::{JsValue, closure::ScopedClosure, prelude::wasm_bindgen};
use web_sys::{HtmlElement, Node, console, js_sys::futures::spawn_local};

use crate::{templates::ParseNode, try_html};

#[wasm_bindgen(inline_js = r#"
export class JsHtmlConnect extends HTMLElement {
    #onconnect;
    #disconnect;

    constructor(onconnect) {
        super();
        this.style.setProperty("display", "none", "important");
        this.setAttribute("role", "none");

        this.#onconnect = onconnect;
        this.#disconnect = null;
    }

    connectedCallback() {
        if (this.#onconnect != null) {
            this.#disconnect = this.#onconnect(this);
            this.#onconnect = null;
        }
    }

    disconnectedCallback() {
        if (this.#disconnect != null) {
            this.#disconnect(this);
            this.#disconnect = null;
        }
    }
}

customElements.define("jsplus-connect", JsHtmlConnect);
"#)]
extern "C" {
    #[wasm_bindgen(extends = HtmlElement, js_name = "JsHtmlConnect")]
    pub type JsHtmlConnect;

    #[wasm_bindgen(constructor, js_class = "JsHtmlConnect")]
    pub fn new(
        closure: ScopedClosure<
            'static,
            dyn FnMut(JsHtmlConnect) -> Option<ScopedClosure<'static, dyn FnMut(JsHtmlConnect)>>,
        >,
    ) -> JsHtmlConnect;
}

//////////////////////////////////////////////////////////// Promises

#[allow(non_snake_case)]
pub(crate) fn new_JsHtmlConnect_future<T>(future: BoxFuture<'static, T>) -> JsHtmlConnect
where
    T: ParseNode + 'static,
{
    let closure = ScopedClosure::once(|elem_connect: JsHtmlConnect| {
        spawn_local(async move {
            let value = future.await;
            // template the result and add it
            let res = try_html!(value).and_then(|n| elem_connect.replace_with_with_node_1(&n));
            if let Err(err) = res {
                console::error_1(&err);
                elem_connect.remove();
            }
        });
        None
    });
    JsHtmlConnect::new(closure)
}

impl<T> ParseNode for BoxFuture<'static, T>
where
    T: ParseNode + 'static,
{
    fn adapt(self, node: &Node) -> Result<(), JsValue> {
        let elem_connect = new_JsHtmlConnect_future(self);
        node.append_child(&elem_connect)?;
        Ok(())
    }
}

//////////////////////////////////////////////////////////// Callbacks

#[allow(non_snake_case)]
pub(crate) fn new_JsHtmlConnect_lifecycle(lifecycle: LifeCycle) -> JsHtmlConnect {
    let closure = ScopedClosure::once(|_| {
        let cleanups = lifecycle.resolve();
        if cleanups.len() > 0 {
            Some(ScopedClosure::once(|_| {
                for cleanup in cleanups {
                    cleanup();
                }
            }))
        } else {
            None
        }
    });
    JsHtmlConnect::new(closure)
}

pub struct LifeCycle {
    callbacks: Vec<Box<dyn FnOnce() -> Option<Box<dyn FnOnce()>>>>,
}

impl LifeCycle {
    pub fn new() -> Self {
        Self {
            callbacks: Vec::with_capacity(1),
        }
    }

    pub fn from_vec(callbacks: Vec<Box<dyn FnOnce() -> Option<Box<dyn FnOnce()>>>>) -> Self {
        Self { callbacks }
    }

    pub fn register(&mut self, callback: Box<dyn FnOnce() -> Option<Box<dyn FnOnce()>>>) {
        self.callbacks.push(callback);
    }

    fn resolve(self) -> Vec<Box<dyn FnOnce()>> {
        self.callbacks
            .into_iter()
            .flat_map(|post_render| post_render())
            .collect()
    }
}

impl ParseNode for LifeCycle {
    fn adapt(self, node: &Node) -> Result<(), JsValue> {
        let elem_connect = new_JsHtmlConnect_lifecycle(self);
        node.append_child(&elem_connect)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, rc::Rc};

    use futures::FutureExt;
    use wasm_bindgen::JsCast;
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};
    use web_sys::Element;

    use crate::{
        templates::{html, htmlconnect::LifeCycle},
        utils::{
            doc,
            tests::{ListChildren, generate_div, yield_ev},
        },
    };

    wasm_bindgen_test_configure!(run_in_browser);

    // Promises

    #[wasm_bindgen_test]
    async fn promise_simple() {
        let frag = html!({ async { "ciao" }.boxed() });
        let div = generate_div();
        div.append_with_node_1(&frag).unwrap();

        yield_ev(1).await;

        assert_eq!(div.text_content().as_deref(), Some("ciao"));
    }

    #[wasm_bindgen_test]
    async fn promise_template() {
        // ideally this should be an array
        let elems = async { html!(<p>"ciao"</p> <div>"test"</div>) }.boxed();
        let frag = html!(elems);
        let div = generate_div();
        div.append_with_node_1(&frag).unwrap();

        yield_ev(1).await;

        let tags: Vec<_> = div
            .list_children()
            .into_iter()
            .map(|n| n.dyn_ref::<Element>().map(|t| t.tag_name()))
            .collect();

        assert_eq!(tags, [Some("P".into()), Some("DIV".into())]);
    }

    #[wasm_bindgen_test]
    async fn promise_node() {
        let elem = async { doc().unwrap().create_element("p").unwrap() }.boxed();
        let frag = html!(elem);
        let div = generate_div();
        div.append_with_node_1(&frag).unwrap();

        yield_ev(1).await;

        let tags: Vec<_> = div
            .list_children()
            .into_iter()
            .map(|n| n.dyn_ref::<Element>().map(|t| t.tag_name()))
            .collect();

        assert_eq!(tags, [Some("P".into())]);
    }

    #[wasm_bindgen_test]
    async fn promise_fail() {
        let res = async {
            let v: Option<String> = None;
            v
        }
        .boxed();
        let frag = html!(res);
        let div = generate_div();
        div.append_with_node_1(&frag).unwrap();

        yield_ev(1).await;

        assert_eq!(div.list_children().len(), 0);
    }

    // Lifecycles

    #[wasm_bindgen_test]
    async fn post_render() {
        let res = Rc::new(RefCell::new(false));
        let _res = res.clone();
        let lc = LifeCycle::from_vec(vec![Box::new(move || {
            *_res.borrow_mut() = true;
            None
        })]);

        let frag = html!(lc);
        generate_div().append_child(&frag).unwrap();

        assert!(*res.borrow());
    }

    #[wasm_bindgen_test]
    async fn multi_ordered_post_render() {
        let res = Rc::new(RefCell::new(0));
        let res1 = res.clone();
        let res2 = res.clone();
        let lc = LifeCycle::from_vec(vec![
            Box::new(move || {
                let mut v = res1.borrow_mut();
                if *v == 0 {
                    *v = 1;
                }
                None
            }),
            Box::new(move || {
                let mut v = res2.borrow_mut();
                if *v == 1 {
                    *v = 2;
                }
                None
            }),
        ]);

        let frag = html!(lc);
        generate_div().append_child(&frag).unwrap();

        assert_eq!(*res.borrow(), 2)
    }

    #[wasm_bindgen_test]
    async fn cleanup() {
        let cleaned = Rc::new(RefCell::new(false));
        let _cleaned = cleaned.clone();
        let lc = LifeCycle::from_vec(vec![Box::new(|| {
            Some(Box::new(move || {
                *_cleaned.borrow_mut() = true;
            }))
        })]);

        let frag = html!(lc);
        let div = generate_div();
        div.append_child(&frag).unwrap();

        // remove it to trigger the cleanup
        div.remove();

        assert!(*cleaned.borrow());
    }

    #[wasm_bindgen_test]
    async fn multi_cleanup() {
        let res = Rc::new(RefCell::new(0));
        let res1 = res.clone();
        let res2 = res.clone();
        let lc = LifeCycle::from_vec(vec![
            Box::new(|| {
                Some(Box::new(move || {
                    let mut v = res1.borrow_mut();
                    if *v == 0 {
                        *v = 1;
                    }
                }))
            }),
            Box::new(|| {
                Some(Box::new(move || {
                    let mut v = res2.borrow_mut();
                    if *v == 1 {
                        *v = 2;
                    }
                }))
            }),
        ]);

        let frag = html!(lc);
        let div = generate_div();
        div.append_child(&frag).unwrap();

        // remove it to trigger the cleanup
        div.remove();

        assert_eq!(*res.borrow(), 2)
    }
}

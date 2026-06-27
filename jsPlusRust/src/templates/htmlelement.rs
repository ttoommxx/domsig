use wasm_bindgen::{
    JsValue,
    prelude::{ScopedClosure, wasm_bindgen},
};
use web_sys::{
    DocumentFragment, Element, HtmlElement, Node, console,
    js_sys::{Promise, futures::spawn_local},
};

use crate::{html, templates::ParseNode};

#[wasm_bindgen(inline_js = r#"
export class JsPlusConnect extends HTMLElement {
    #onconnect;

    constructor(onconnect) {
        super();
        this.style.setProperty("display", "none", "important");
        this.setAttribute("role", "none");

        this.#onconnect = onconnect;
    }

    connectedCallback() {
        if (this.#onconnect != null) {
            this.#onconnect(this);
            this.#onconnect = null;
        }
    }
}

customElements.define("jsplus-connect", JsPlusConnect);
"#)]
extern "C" {
    #[wasm_bindgen(extends = HtmlElement, js_name = "JsPlusConnect")]
    pub type JsPlusConnect;

    #[wasm_bindgen(constructor, js_class = "JsPlusConnect")]
    pub fn new(closure: ScopedClosure<'static, dyn FnMut(JsPlusConnect)>) -> JsPlusConnect;
}

// TODO: above we hand control to the event loop twice, but in JS we can do this in one.
// Find a way to fix this and change the unit tests to yield only once

pub(crate) fn create_HtmlConnect(promise: &Promise) -> JsPlusConnect {
    let promise = promise.clone();
    let closure = ScopedClosure::once(|elem: JsPlusConnect| {
        spawn_local(async move {
            let chain = promise
                .await
                .map(Node::from) // convert the result to a node
                .and_then(|node| elem.replace_with_with_node_1(&node));
            if let Err(err) = chain {
                elem.remove();
                console::error_1(&err);
            }
        })
    });
    JsPlusConnect::new(closure)
}

macro_rules! impl_ParseNode_Promise {
    ($t:ty) => {
        impl ParseNode<$t> for Promise {
            fn adapt(&self, node: &$t) -> Result<(), JsValue> {
                let elem_connect: &Node = &create_HtmlConnect(self);
                node.append_with_node_1(&elem_connect)?;
                Ok(())
            }
        }
    };
}

impl_ParseNode_Promise!(Element);
impl_ParseNode_Promise!(DocumentFragment);

// TODO: write tests

#[cfg(test)]
mod tests {
    use wasm_bindgen::{JsCast, JsValue};
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};
    use web_sys::{Element, js_sys::Promise};

    use crate::{
        templates::html,
        utils::{
            doc, generate_div,
            tests::{ListChildren, yield_ev},
        },
    };

    wasm_bindgen_test_configure!(run_in_browser);

    #[wasm_bindgen_test]
    async fn promise_simple() {
        let ciao = Promise::resolve(&JsValue::from_str("ciao"));
        let frag = html!(ciao);
        let div = generate_div();
        div.append_with_node_1(&frag).unwrap();

        yield_ev(2).await;

        assert_eq!(div.text_content().as_deref(), Some("ciao"));
    }

    #[wasm_bindgen_test]
    async fn promise_template() {
        // ideally this should be an array
        let elems = Promise::resolve(&JsValue::from(html!(<p>"ciao"</p> <div>"test"</div>)));
        let frag = html!(elems);
        let div = generate_div();
        div.append_with_node_1(&frag).unwrap();

        yield_ev(2).await;

        let tags: Vec<_> = div
            .list_children()
            .into_iter()
            .map(|n| n.dyn_ref::<Element>().map(|t| t.tag_name()))
            .collect();

        assert_eq!(tags, [Some("P".into()), Some("DIV".into())]);
    }

    #[wasm_bindgen_test]
    async fn promise_node() {
        let elem = Promise::resolve(&JsValue::from(doc().create_element("p").unwrap()));
        let frag = html!(elem);
        let div = generate_div();
        div.append_with_node_1(&frag).unwrap();

        yield_ev(2).await;

        let tags: Vec<_> = div
            .list_children()
            .into_iter()
            .map(|n| n.dyn_ref::<Element>().map(|t| t.tag_name()))
            .collect();

        assert_eq!(tags, [Some("P".into())]);
    }

    #[wasm_bindgen_test]
    async fn promise_fail() {
        let res = Promise::reject(&JsValue::NULL);
        let frag = html!(res);
        let div = generate_div();
        div.append_with_node_1(&frag).unwrap();

        yield_ev(2).await;

        assert_eq!(div.list_children().len(), 0);
    }
}

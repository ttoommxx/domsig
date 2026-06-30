use wasm_bindgen::{
    JsValue,
    convert::FromWasmAbi,
    prelude::{ScopedClosure, wasm_bindgen},
};
use web_sys::{
    HtmlElement, Node, console,
    js_sys::{Promise, futures::spawn_local},
};

use crate::{html, templates::ParseNode};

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
        this.#disconnect = this.#onconnect(this);
    }

    disconnectedCallback() {
        if (this.#disconnect != null) {
            this.#disconnect(this);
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

// TODO: above we hand control to the event loop twice, but in JS we can do this in one.
// Find a way to fix this and change the unit tests to yield only once

pub(crate) fn create_JsHtmlConnect_promise<T>(promise: Promise<T>) -> JsHtmlConnect
where
    T: ParseNode + FromWasmAbi + 'static,
{
    let closure = ScopedClosure::once(|elem: JsHtmlConnect| {
        spawn_local(async move {
            let chain = promise
                .await
                .map(|res_p| html!(res_p)) // template the result
                .and_then(|node| elem.replace_with_with_node_1(&node));
            if let Err(err) = chain {
                console::error_1(&err);
                elem.remove();
            }
        });
        None
    });
    JsHtmlConnect::new(closure)
}

impl<T> ParseNode for Promise<T>
where
    T: ParseNode + FromWasmAbi + 'static,
{
    fn adapt(self, node: &Node) -> Result<(), JsValue> {
        let elem_connect = create_JsHtmlConnect_promise(self);
        node.append_child(&elem_connect)?;
        Ok(())
    }
}

//////////////////////////////////////////////////////////// Callbacks

#[cfg(test)]
mod tests {
    use wasm_bindgen::{JsCast, JsValue};
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};
    use web_sys::{
        Element,
        js_sys::{JsString, Promise},
    };

    use crate::{
        templates::html,
        utils::{
            doc,
            tests::{ListChildren, generate_div, yield_ev},
        },
    };

    wasm_bindgen_test_configure!(run_in_browser);

    #[wasm_bindgen_test]
    async fn promise_simple() {
        let ciao = Promise::resolve(&JsString::from("ciao"));
        let frag = html!(ciao);
        let div = generate_div();
        div.append_with_node_1(&frag).unwrap();

        yield_ev(2).await;

        assert_eq!(div.text_content().as_deref(), Some("ciao"));
    }

    #[wasm_bindgen_test]
    async fn promise_template() {
        // ideally this should be an array
        let elems = Promise::resolve(&html!(<p>"ciao"</p> <div>"test"</div>));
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
        let elem = Promise::resolve(&doc().create_element("p").unwrap());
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

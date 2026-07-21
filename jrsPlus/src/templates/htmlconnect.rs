use wasm_bindgen::{JsValue, closure::ScopedClosure, prelude::wasm_bindgen};
use web_sys::{Element, HtmlElement, Node, console, js_sys::futures::spawn_local};

use crate::{
    templates::{ParseNode, try_html},
    utils::Task,
};

#[wasm_bindgen(inline_js = r#"
export class JsHtmlConnect extends HTMLElement {
    #onconnect;
    #ondisconnect;

    constructor(onconnect) {
        super();
        this.style.setProperty("display", "none", "important");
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

customElements.define("jsplus-connect", JsHtmlConnect);
"#)]
extern "C" {
    #[wasm_bindgen(
        extends = HtmlElement,
        extends = Element,
        extends = Node,
        js_name = "JsHtmlConnect"
    )]
    pub(crate) type JsHtmlConnect;

    #[wasm_bindgen(constructor, js_class = "JsHtmlConnect")]
    pub(crate) fn new(
        closure: ScopedClosure<
            'static,
            dyn FnMut(JsHtmlConnect) -> Option<ScopedClosure<'static, dyn FnMut(JsHtmlConnect)>>,
        >,
    ) -> JsHtmlConnect;
}

//////////////////////////////////////////////////////////// Promises

#[allow(non_snake_case)]
fn new_JsHtmlConnect_future<T>(future: Task<'static, T>) -> JsHtmlConnect
where
    T: ParseNode + 'static,
{
    // TODO: maybe it's ok to replace with here - because the component is owned by a document fragment..?

    let closure = ScopedClosure::once(|elem: JsHtmlConnect| {
        spawn_local(async move {
            let value = future.await;
            // template the result and add it
            let res = try_html!(value).and_then(|n| elem.replace_with_with_node_1(&n));
            if let Err(err) = res {
                console::error_1(&err);
                elem.remove();
            }
        });
        None
    });
    JsHtmlConnect::new(closure)
}

impl<T> ParseNode for Task<'static, T>
where
    T: ParseNode + 'static,
{
    fn adapt(self, node: &Node) -> Result<(), JsValue> {
        let elem_connect = new_JsHtmlConnect_future(self);
        node.append_child(&elem_connect)?;
        Ok(())
    }
}

//////////////////////////////////////////////////////////// Test

#[cfg(test)]
mod tests {
    use futures::FutureExt;
    use wasm_bindgen::JsCast;
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};
    use web_sys::Element;

    use crate::{
        templates::html,
        utils::{
            doc,
            tests::{ListChildren, generate_div, yield_ev},
        },
    };

    wasm_bindgen_test_configure!(run_in_browser);

    // Promises

    #[wasm_bindgen_test]
    async fn promise_simple() {
        let frag = html!({ async { "ciao" }.boxed_local() });
        let div = generate_div();
        div.append_with_node_1(&frag).unwrap();

        yield_ev(1).await;

        assert_eq!(div.text_content().as_deref(), Some("ciao"));
    }

    #[wasm_bindgen_test]
    async fn promise_template() {
        // ideally this should be an array
        let elems = async { html!(<p>"ciao"</p> <div>"test"</div>) }.boxed_local();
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
        let elem = async { doc().unwrap().create_element("p").unwrap() }.boxed_local();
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
        .boxed_local();
        let frag = html!(res);
        let div = generate_div();
        div.append_with_node_1(&frag).unwrap();

        yield_ev(1).await;

        assert_eq!(div.list_children().len(), 0);
    }
}

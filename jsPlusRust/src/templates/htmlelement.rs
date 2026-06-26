use wasm_bindgen::{
    JsCast, JsValue,
    prelude::{ScopedClosure, wasm_bindgen},
};
use web_sys::{
    Element, Node, console,
    js_sys::futures::{future_to_promise, spawn_local},
};

#[wasm_bindgen(inline_js = r#"
class HtmlConnect extends HTMLElement {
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
customElements.define("jsplus-connect", HtmlConnect);
"#)]
extern "C" {}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen]
    pub type HtmlConnect;

    #[wasm_bindgen(constructor, js_class = HtmlConnect)]
    pub fn new(promise: ScopedClosure<'static, dyn FnMut(Element)>) -> HtmlConnect;
}

pub(crate) fn create_HtmlConnect<F, R, E>(future: F) -> HtmlConnect
where
    F: Future<Output = Result<R, E>> + 'static,
    JsValue: From<R>,
    JsValue: From<E>,
{
    let promise = future_to_promise(async move {
        let res = future.await;
        res.map(JsValue::from).map_err(JsValue::from)
    });
    let callback = |elem: Element| {
        spawn_local(async move {
            let chain = promise
                .await
                .and_then(JsCast::dyn_into::<Node>)
                .and_then(|node| elem.replace_with_with_node_1(&node));
            if let Err(err) = chain {
                console::error_1(&err);
            }
        })
    };
    let closure = ScopedClosure::once(callback);
    HtmlConnect::new(closure)
}

// TODO: write tests

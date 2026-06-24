use wasm_bindgen::prelude::wasm_bindgen;
use web_sys::js_sys::{Promise, futures::future_to_promise};

// #[wasm_bindgen]
// pub struct HtmlConnect {
//     future: Promise,
// }

// #[wasm_bindgen]
// impl HtmlConnect {
//     #[wasm_bindgen(constructor)]
//     pub fn new(future: Promise) -> Self {
//         HtmlConnect { future }
//     }

//     pub fn connected_callback(&self) {
//         web_sys::console::log_1(&"Connected!".into());
//     }
// }

// pub fn new_htmlconnect<F, R, E>(future: F) -> HtmlConnect
// where
//     F: Future<Output = Result<R, E>> + 'static,
//     JsValue: From<R>,
//     JsValue: From<E>,
// {
//     let promise = future_to_promise(async move {
//         let res = future.await;
//         res.map(JsValue::from).map_err(JsValue::from)
//     });
//     HtmlConnect::new(promise)
// }

// #[wasm_bindgen(inline_js = r#"
// class jsPlusConnect extends HTMLElement {
//     #onconnect;

//     constructor(onconnect) {
//         super();
//         const wasm = new wasm_bindgen.HtmlConnect();
//         this.style.setProperty("display", "none", "important");
//         this.setAttribute("role", "none");

//         this.#onconnect = function () {
//             this.#onconnect = noop;
//             wasm.connected_callback.call(this);
//         };
//     }

//     connectedCallback() {
//         this.#onconnect();
//     }
// }
// customElements.define("jsplus-connect", jsPlusConnect);
// "#)]
// extern "C" {}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = HTMLElement)]
    pub type HTMLElement;

    #[wasm_bindgen(extends = HTMLElement)]
    pub type CustomElement;

    #[wasm_bindgen(constructor)]
    pub fn new(promise: Promise) -> CustomElement;

    // #[wasm_bindgen(method, js_name = connectedCallback)]
    // fn register_event(
    //     this: &JsElement,
    //     attr: &str,
    //     callback: ScopedClosure<'static, dyn FnMut(web_sys::Event)>,
    // );
}

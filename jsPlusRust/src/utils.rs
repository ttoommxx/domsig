use wasm_bindgen::{JsValue, prelude::wasm_bindgen};
use web_sys::{
    Document,
    js_sys::{self, Promise},
    window,
};

/// Return document from window.
pub(crate) fn doc() -> Document {
    window()
        .expect("No window found")
        .document()
        .expect("No document found")
}

/// Convert an identifier or a literal to a str.
#[macro_export]
macro_rules! __to_str {
    ($i:ident) => {
        stringify!($i)
    };
    ($i:literal) => {
        $i
    };
    ($($tt:tt)*) => {
        compile_error!("Cannot convert token to string.");
    };
}

/// Yield control to the event loop n times.
pub(crate) async fn yield_ev(n: usize) {
    for _ in 0..n {
        let _ = Promise::resolve(&JsValue::NULL).await;
    }
}

#[wasm_bindgen(inline_js = r#"
export function js_setTimeout(ms) {
    return new Promise(r => setTimeout(r, ms));
}
"#)]
extern "C" {
    pub(crate) fn js_setTimeout(ms: u32) -> js_sys::Promise;
}

/// Push current stack on the macro queue n times.
pub(crate) async fn push_macroqueue(n: usize) {
    for _ in 0..n {
        let _ = js_setTimeout(0).await;
    }
}

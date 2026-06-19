use wasm_bindgen::JsValue;
use web_sys::{Document, js_sys::Promise, window};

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

/// Return an empty promise. It can be used to yield control to the event loop.
pub fn yield_ev() -> Promise {
    Promise::resolve(&JsValue::NULL)
}

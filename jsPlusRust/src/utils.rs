use std::array;

use wasm_bindgen::{JsCast, JsValue, prelude::wasm_bindgen};
use web_sys::{
    Document, Element,
    js_sys::{self, Array, JsString, Promise, Reflect},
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

/// Register a Js value to an element lifecycle.
pub(crate) fn add_element_lifecycle(elem: &Element, value: &JsValue) -> Result<(), JsValue> {
    let key = JsString::from("__array_lifecycle");
    let maybe_array = Reflect::get_str(elem, &key)?;
    let array = if let Some(array) = maybe_array {
        array.dyn_into()?
    } else {
        let new_array = Array::new();
        Reflect::set_str(elem, &key, &new_array)?;
        new_array
    };
    array.push(value);
    Ok(())
}

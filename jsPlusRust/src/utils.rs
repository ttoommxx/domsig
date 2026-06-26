use std::any::Any;

use wasm_bindgen::{
    JsCast, JsValue,
    prelude::{ScopedClosure, wasm_bindgen},
};
use web_sys::{
    Document, Element, Event,
    js_sys::{Array, JsString, Reflect},
    window,
};

//////////////////////////////////////////////////////////// Macros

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

//////////////////////////////////////////////////////////// DOM and JS generic utilities

/// Return document from window.
pub(crate) fn doc() -> Document {
    window()
        .expect("No window found")
        .document()
        .expect("No document found")
}

//////////////////////////////////////////////////////////// Element owning methods

/// Register a JS value to an element lifecycle by having it own its reference.
pub(crate) fn add_element_lifecycle<F>(elem: &Element, value: F) -> Result<(), JsValue>
where
    F: 'static,
{
    // Read the current list of elements, if it does not exists create it on the spot
    let key = JsString::from("__array_lifecycle");
    let maybe_array = Reflect::get_str(elem, &key)?;
    let array = if let Some(array) = maybe_array {
        array.dyn_into()?
    } else {
        let new_array = Array::new();
        Reflect::set_str(elem, &key, &new_array)?;
        new_array
    };

    // Wrap the element into a container and add it to the list
    #[wasm_bindgen(private)]
    #[allow(dead_code)]
    struct Wrapper(Box<dyn Any>);
    let wrapper = Wrapper(Box::new(value));

    array.push(&wrapper.into());
    Ok(())
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = Element)]
    pub type EventElement;

    #[wasm_bindgen(method, js_name = addEventListener)]
    fn register_event(
        this: &EventElement,
        attr: &str,
        callback: ScopedClosure<'static, dyn FnMut(Event)>,
    );
}

/// Register a callback to an Element and have it own its reference.
pub(crate) fn register_event(
    elem: &Element,
    attr: &str,
    callback: ScopedClosure<'static, dyn FnMut(Event)>,
) -> Result<(), JsValue> {
    match elem.dyn_ref::<EventElement>() {
        Some(elem) => {
            elem.register_event(attr, callback);
            Ok(())
        }
        None => Err(JsValue::from_str(
            "Could not convert Element to an EventElement",
        )),
    }
}

//////////////////////////////////////////////////////////// Testing utilities

#[cfg(test)]
pub(crate) mod tests {
    use wasm_bindgen::JsValue;
    use web_sys::js_sys::Promise;

    /// Yield control to the event loop n times.
    pub(crate) async fn yield_ev(n: usize) {
        for _ in 0..n {
            let _ = Promise::resolve(&JsValue::NULL).await;
        }
    }

    // use wasm_bindgen::prelude::wasm_bindgen;

    // #[wasm_bindgen(inline_js = r#"
    // export function js_setTimeout(ms) {
    //     return new Promise(r => setTimeout(r, ms));
    // }
    // "#)]
    // extern "C" {
    //     pub(crate) fn js_setTimeout(ms: u32) -> Promise;
    // }

    // /// Push current stack on the macro queue n times.
    // pub(crate) async fn push_macroqueue(n: usize) {
    //     for _ in 0..n {
    //         let _ = js_setTimeout(0).await;
    //     }
    // }
}

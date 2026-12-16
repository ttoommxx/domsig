use std::pin::Pin;

use wasm_bindgen::JsValue;
use web_sys::{Document, window};

//////////////////////////////////////////////////////////// Macros

macro_rules! __console_debug {
    ($msg_type:ident $(, $arg:expr)*) => {{
        #[cfg(all(debug_assertions, test))]
        {
            use $crate::__private::web_sys::{js_sys, console};

            let arr = js_sys::Array::new();
            $( arr.push(&$arg.into()); )*
            console::$msg_type(&arr);
        }
    }};
}

pub(crate) use __console_debug;

/// Convert an identifier or a literal to a str.
#[doc(hidden)]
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

pub use __to_str;

//////////////////////////////////////////////////////////// Helpers to check whether signal should propagate

pub(crate) fn check_changed<R>(a: &R, b: &R) -> bool
where
    R: PartialEq,
{
    a != b
}

pub(crate) fn always_changed<R>(_a: &R, _b: &R) -> bool {
    true
}

//////////////////////////////////////////////////////////// DOM and JS generic utilities

/// Return document from window.
pub fn doc() -> Result<Document, JsValue> {
    let window = window()
        .ok_or("Window not found")?
        .document()
        .ok_or("Document not found")?;
    Ok(window)
}

pub(crate) type Task<'a, Output = ()> = Pin<Box<dyn Future<Output = Output> + 'a>>;

//////////////////////////////////////////////////////////// Testing utilities

#[cfg(test)]
pub(crate) mod tests {
    use std::{cell::Cell, rc::Rc};

    use wasm_bindgen::{JsCast, JsValue};
    use web_sys::{CssStyleDeclaration, HtmlElement, Node, js_sys::Promise};

    use crate::utils::doc;

    /// Yield control to the event loop n times.
    pub(crate) async fn yield_ev(n: usize) {
        for _ in 0..n {
            Promise::resolve(&JsValue::NULL).await.unwrap();
        }
    }

    /// Trait to return a vector of children
    pub(crate) trait ListChildren {
        fn list_children(&self) -> Vec<Node>;
    }

    impl ListChildren for Node {
        fn list_children(&self) -> Vec<Node> {
            let children = self.child_nodes();
            let mut res = Vec::with_capacity(children.length() as usize);
            for i in 0..children.length() {
                if let Some(n) = children.get(i) {
                    res.push(n);
                }
            }
            res
        }
    }

    /// Return a random new node
    pub(crate) fn generate_div() -> HtmlElement {
        (|| -> Result<HtmlElement, JsValue> {
            let doc = doc()?;
            let elem = doc.create_element("div")?.dyn_into::<HtmlElement>()?;
            doc.body()
                .ok_or_else(|| JsValue::from("Body not found"))?
                .append_with_node_1(&elem)?;
            Ok(elem)
        })()
        .unwrap()
    }

    /// Given a node (for example a fragment), get the style of the first child
    pub(crate) fn style_first_child(frag: &Node) -> CssStyleDeclaration {
        frag.first_child()
            .unwrap()
            .dyn_into::<HtmlElement>()
            .unwrap()
            .style()
    }

    /// This struct is used to test drops
    pub(crate) struct ValueTestDrop(Rc<Cell<bool>>);

    impl ValueTestDrop {
        pub(crate) fn new() -> (Self, Rc<Cell<bool>>) {
            let rc_cell = Rc::new(Cell::new(false));
            (ValueTestDrop(rc_cell.clone()), rc_cell)
        }
    }

    impl Drop for ValueTestDrop {
        fn drop(&mut self) {
            self.0.replace(true);
        }
    }
}

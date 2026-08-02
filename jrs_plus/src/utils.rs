use std::{any::Any, pin::Pin};

use wasm_bindgen::JsValue;
use web_sys::{Document, window};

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
pub fn doc() -> Result<Document, JsValue> {
    window()
        .ok_or_else(|| JsValue::from("Window not found"))?
        .document()
        .ok_or_else(|| JsValue::from("Document not found"))
}

pub(crate) type Task<'a, Output = ()> = Pin<Box<dyn Future<Output = Output> + 'a>>;

//////////////////////////////////////////////////////////// Testing utilities

#[cfg(test)]
pub(crate) mod tests {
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
}

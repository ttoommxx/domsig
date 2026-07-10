use std::{cell::Cell, rc::Rc};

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

//////////////////////////////////////////////////////////// Mini struct to flag queued state

pub(crate) struct QueuedToken(Rc<Cell<bool>>);

impl QueuedToken {
    pub(crate) fn new() -> Self {
        QueuedToken(Rc::new(Cell::new(false)))
    }

    pub(crate) fn try_queue(&self) -> Option<Self> {
        if self.0.get() {
            None
        } else {
            self.0.set(true);
            Some(QueuedToken(self.0.clone()))
        }
    }
}

impl Drop for QueuedToken {
    fn drop(&mut self) {
        self.0.set(false);
    }
}

#[cfg(test)]
mod tests_queue {
    // TODO: TEST ME
}

//////////////////////////////////////////////////////////// DOM and JS generic utilities

/// Return document from window.
pub(crate) fn doc() -> Result<Document, JsValue> {
    window()
        .ok_or_else(|| JsValue::from("Window not found"))?
        .document()
        .ok_or_else(|| JsValue::from("Document not found"))
}

//////////////////////////////////////////////////////////// Testing utilities

#[cfg(test)]
pub(crate) mod tests {
    use wasm_bindgen::{JsCast, JsValue};
    use web_sys::{CssStyleDeclaration, Element, HtmlElement, Node, js_sys::Promise};

    use crate::utils::doc;

    /// Yield control to the event loop n times.
    pub(crate) async fn yield_ev(n: usize) {
        for _ in 0..n {
            let _ = Promise::resolve(&JsValue::NULL).await;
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
    pub(crate) fn generate_div() -> Element {
        (|| -> Result<Element, JsValue> {
            let doc = doc()?;
            let elem = doc.create_element("div")?;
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

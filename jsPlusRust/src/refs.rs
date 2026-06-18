use std::{cell::OnceCell, rc::Rc};

use wasm_bindgen::JsValue;
use web_sys::Element;

use crate::template::ParseAttr;

/// Reference struct, pass as an attribute to nodes to insert a reference in it.
///
/// It can only be set once.
#[derive(Debug, Clone)]
pub struct Ref(Rc<OnceCell<Element>>);

impl Ref {
    /// Initialise as empty.
    pub fn new() -> Self {
        Self(Rc::new(OnceCell::new()))
    }

    /// Get a copy of the Element node if it has been set already.
    pub fn get(&self) -> Option<Element> {
        self.0.get().cloned()
    }

    /// Set the node.
    pub(crate) fn set(&mut self, t: Element) -> Result<(), Element> {
        self.0.set(t)
    }
}

impl ParseAttr<Ref> for Ref {
    fn adapt(mut self, node: &Element, _attr: &str) -> Result<(), JsValue> {
        self.set(node.clone())?;
        Ok(())
    }
}

//////////////////////////////////////////////////////////// TESTS

#[cfg(test)]
mod tests {
    use wasm_bindgen::JsCast;
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

    use crate::{H, refs::Ref, template::doc};

    wasm_bindgen_test_configure!(run_in_browser);

    // REFERENCES

    #[wasm_bindgen_test]
    fn ref_none() {
        let rf = Ref::new();
        assert_eq!(rf.get(), None);
    }

    #[wasm_bindgen_test]
    fn ref_ok() {
        let node = doc().create_element("div").unwrap();
        let mut rf = Ref::new();
        rf.set(node.clone()).unwrap();
        assert_eq!(rf.get(), Some(node));
    }

    // TEMPLATING

    #[wasm_bindgen_test]
    fn in_template() {
        let rf = Ref::new();
        let _ = H!(<div ref = { rf.clone() }>"hello kitty"</div>);
        assert!(matches!(rf.get(), Some(_)));
        let child: Result<web_sys::Element, _> = rf.get().clone().take().unwrap().dyn_into();
        assert!(matches!(child, Ok(_)));
        let text = child.unwrap().text_content();
        assert_eq!(text.as_deref(), Some("hello kitty"));
    }
}

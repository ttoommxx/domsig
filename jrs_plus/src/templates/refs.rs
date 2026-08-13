use std::{array, cell::OnceCell, rc::Rc};

use wasm_bindgen::JsValue;
use web_sys::{Element, js_sys::WeakRef};

use crate::templates::{Ctx, ParseAttrExpr};

/// Reference struct, pass as an attribute to nodes to insert a reference in it.
///
/// It can only be set once.
#[derive(Debug, Clone)]
pub struct Ref(Rc<OnceCell<WeakRef<Element>>>);

impl Ref {
    /// Initialise as empty.
    pub fn new() -> Self {
        Self(Rc::new(OnceCell::new()))
    }

    /// Initialize N references
    pub fn clones<const N: usize>() -> [Self; N] {
        Self::new().self_clones()
    }

    /// Initialize N references
    pub fn self_clones<const N: usize>(&self) -> [Self; N] {
        array::from_fn(|_| self.clone())
    }

    /// Get a copy of the element if it has been set already.
    pub fn get(&self) -> Option<Element> {
        self.0.get().and_then(|weak_ref| weak_ref.deref())
    }

    /// Set the element.
    pub fn set(&self, elem: &Element) -> Result<(), JsValue> {
        self.0.set(WeakRef::new(elem))?;
        Ok(())
    }
}

impl ParseAttrExpr<&Ref> for &Ref {
    fn adapt(self, node: &Element, _ctx: &mut Ctx) -> Result<(), JsValue> {
        self.set(&node)?;
        Ok(())
    }
}

impl ParseAttrExpr<Ref> for Ref {
    fn adapt(self, node: &Element, _ctx: &mut Ctx) -> Result<(), JsValue> {
        self.set(&node)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use wasm_bindgen::{JsCast, prelude::Upcast};
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};
    use web_sys::Element;

    use crate::{
        templates::{Ref, html},
        utils::{doc, tests::generate_div},
    };

    wasm_bindgen_test_configure!(run_in_browser);

    // REFERENCES

    #[wasm_bindgen_test]
    fn ref_none() {
        let rf = Ref::new();
        assert_eq!(rf.get(), None);
    }

    #[wasm_bindgen_test]
    fn ref_clones() {
        let [rf, rf2] = Ref::clones();
        let div = generate_div();
        rf.set(&div).unwrap();
        assert_eq!(rf2.get(), Some(div.into()));
    }

    #[wasm_bindgen_test]
    fn ref_ok() {
        let node = doc().unwrap().create_element("div").unwrap();
        let rf = Ref::new();
        rf.set(&node).unwrap();
        assert_eq!(rf.get(), Some(node.upcast_into()));
    }

    // TEMPLATING

    #[wasm_bindgen_test]
    fn template() {
        let rf = &Ref::new();
        let _h = html!(<div { rf }>"hello kitty"</div>);
        assert_matches!(rf.get(), Some(_));
        let child: Element = rf.get().clone().take().unwrap().dyn_into().unwrap();
        let text = child.text_content();
        assert_eq!(text.as_deref(), Some("hello kitty"));
    }
}

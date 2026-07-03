use std::{borrow::Cow, collections::HashMap};

use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Element, HtmlElement, console};

use crate::templates::ParseAttrExpr;

//////////////////////////////////////////////////////////// Style objects

#[derive(Debug)]
pub struct Style(pub(crate) HashMap<Cow<'static, str>, String>);

impl Style {
    pub fn map_mut(&mut self) -> &mut HashMap<Cow<'static, str>, String> {
        &mut self.0
    }

    pub fn map(&self) -> &HashMap<Cow<'static, str>, String> {
        &self.0
    }
}

impl PartialEq for Style {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

#[macro_export]
/// Create a style object by passing a dictionary like list {a: b, c: d, ...}.
///
/// The keys (a, c) are converted to string literals, the values (b, d) are simply converted to String by calling to_string().
macro_rules! __style {
    ($($property:tt : $value:expr),*) => {{
        use std::{collections::HashMap, borrow::Cow};
        use $crate::{templates::Style, __to_str};

        let map: HashMap<Cow<'static, str>, String> = HashMap::from([
            $(
                (Cow::from(__to_str!($property)), $value.to_string())
            ),*
        ]);
        Style(map)
    }};
}

pub use __style as style;

//////////////////////////////////////////////////////////// Templates implementations

// Parse style

macro_rules! impl_parseAttrExpr_Style {
    ($t:ty) => {
        impl ParseAttrExpr for $t {
            fn adapt(self, node: &Element) -> Result<(), JsValue> {
                if let Some(node) = node.dyn_ref::<HtmlElement>() {
                    let style = node.style();
                    for (property, value) in &self.0 {
                        style.set_property(property, value)?;
                    }
                } else {
                    console::error_1(&"Element cannot be converted to HtmlElement".into());
                }
                Ok(())
            }
        }
    };
}

impl_parseAttrExpr_Style!(&Style);
impl_parseAttrExpr_Style!(Style);

//////////////////////////////////////////////////////////// Tests

#[cfg(test)]
mod tests {
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

    use crate::{
        templates::{html, style},
        utils::tests::style_first_child,
    };

    wasm_bindgen_test_configure!(run_in_browser);

    #[wasm_bindgen_test]
    fn set_style() {
        let st = &style! {"height": "5px"};
        let frag = html!(<p st>"text"</p>);
        let st_child = style_first_child(&frag);
        assert_eq!(st_child.get_property_value("height").as_deref(), Ok("5px"));
    }

    #[wasm_bindgen_test]
    fn set_2_styles() {
        let st = &style! { "height": 5, "opacity": 0.9 };
        let frag = html!(<img st/>);
        let st_child = style_first_child(&frag);
        assert_eq!(st_child.get_property_value("opacity").as_deref(), Ok("0.9"));
    }
}

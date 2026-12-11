use std::{borrow::Cow, collections::HashMap};

use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Element, HtmlElement};

use crate::{
    templates::{Ctx, ParseAttrExpr},
    utils::__console_debug,
};

//////////////////////////////////////////////////////////// Style objects

pub struct Style(pub(crate) HashMap<Cow<'static, str>, String>);

impl Style {
    pub fn new(map: HashMap<Cow<'static, str>, String>) -> Self {
        Self(map)
    }

    pub fn insert<T, S>(&mut self, key: T, value: S)
    where
        T: Into<Cow<'static, str>>,
        S: Into<String>,
    {
        self.0.insert(key.into(), value.into());
    }

    pub fn delete<T>(&mut self, key: T) -> Option<String>
    where
        T: Into<Cow<'static, str>>,
    {
        self.0.remove(&key.into())
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
        self.0.iter().map(|(k, v)| (k.as_ref(), v.as_ref()))
    }
}

impl PartialEq for Style {
    fn eq(&self, _other: &Self) -> bool {
        // Note: style always return false when comparing so as to be able to modify the DOM at any time.
        false
    }
}

//////////////////////////////////////////////////////////// Macro

/// Create a style object by passing a dictionary like list {a: b, c: d, ...}.
///
/// The keys (a, c) are converted to string literals, the values (b, d) are simply converted to String by calling to_string().
#[doc(hidden)]
#[macro_export]
macro_rules! __style {
    ($($property:tt : $value:expr),*) => {{
        use std::{collections::HashMap, borrow::Cow};
        use $crate::templates::Style;

        let map: HashMap<Cow<'static, str>, String> = HashMap::from([
            $(
                (Cow::from($crate::utils::__to_str!($property)), $value.to_string())
            ),*
        ]);
        Style::new(map)
    }};
}

pub use __style as style;

//////////////////////////////////////////////////////////// Templates implementations

fn adapt_style(style: &Style, node: &Element) -> Result<(), JsValue> {
    if let Some(node) = node.dyn_ref::<HtmlElement>() {
        let css_style = node.style();
        for (property, value) in &style.0 {
            css_style.set_property(property, value)?;
        }
    } else {
        __console_debug!(warn, "Cannot add style to a non HtmlElement");
    }
    Ok(())
}

impl ParseAttrExpr<Style> for Style {
    fn adapt(self, node: &Element, _ctx: &mut Ctx) -> Result<(), JsValue> {
        adapt_style(&self, node)
    }
}

impl ParseAttrExpr<&Style> for &Style {
    fn adapt(self, node: &Element, _ctx: &mut Ctx) -> Result<(), JsValue> {
        adapt_style(self, node)
    }
}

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
        let frag = html!(<p { st }>"text"</p>);
        let st_child = style_first_child(&frag);
        assert_eq!(st_child.get_property_value("height").as_deref(), Ok("5px"));
    }

    #[wasm_bindgen_test]
    fn set_2_styles() {
        let st = &style! { "height": 5, "opacity": 0.9 };
        let frag = html!(<img { st }/>);
        let st_child = style_first_child(&frag);
        assert_eq!(st_child.get_property_value("opacity").as_deref(), Ok("0.9"));
    }
}

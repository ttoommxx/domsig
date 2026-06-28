use std::collections::HashMap;

use wasm_bindgen::{JsCast, prelude::JsValue};
use web_sys::{Element, HtmlElement, console, js_sys::WeakRef};

use crate::{
    signals::{_SignalAsync, _SignalSync, Signal, signal},
    templates::ParseAttrExpr,
    utils::add_element_lifecycle,
};

//////////////////////////////////////////////////////////// STYLE

#[derive(Debug)]
pub struct Style(pub(crate) HashMap<String, String>);

impl Style {
    pub fn map_mut(&mut self) -> &mut HashMap<String, String> {
        &mut self.0
    }

    pub fn map(&self) -> &HashMap<String, String> {
        &self.0
    }
}

impl PartialEq for Style {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

#[macro_export]
macro_rules! __style {
    ($($property:tt : $value:tt),*) => {{
        use std::collections::HashMap;
        use crate::templates::Style;

        let map: HashMap<String, String> = HashMap::from([
            $(
                ($property.to_string(), $value.to_string())
            ),*
        ]);
        Style(map)
    }};
}

pub use __style as style;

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

//////////////////////////////////////////////////////////// TEMPLATING

macro_rules! impl_ParseAttrExpr_adapt {
    () => {
        fn adapt(self, node: &Element) -> Result<(), JsValue> {
            let node = node.clone().dyn_into::<HtmlElement>()?;
            let weak_node = WeakRef::new(&node);

            let signal = signal!(@sync
                |sig_style: &Style| {
                    if let Some(node) = weak_node.deref() {
                        let node_style = node.style();
                        for (property, value) in sig_style.map() {
                            if let Err(e) = node_style.set_property(property, value) {
                                console::error_1(&e);
                            }
                        }
                    }
                },
                self
            );

            add_element_lifecycle(&node, signal)?;
            Ok(())
        }
    };
}

impl<F, I> ParseAttrExpr for Signal<Style, F, _SignalSync<I>>
where
    F: Fn(I) -> Style + 'static,
    I: 'static,
{
    impl_ParseAttrExpr_adapt!();
}

impl<F, I> ParseAttrExpr for Signal<Style, F, _SignalAsync<I>>
where
    F: AsyncFn(I) -> Style + 'static,
    I: 'static,
{
    impl_ParseAttrExpr_adapt!();
}

//////////////////////////////////////////////////////////// Tests

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use wasm_bindgen::JsCast;
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};
    use web_sys::{CssStyleDeclaration, DocumentFragment, HtmlElement};

    use crate::{
        signals::signal,
        templates::{html, style},
        utils::tests::yield_ev,
    };

    wasm_bindgen_test_configure!(run_in_browser);

    fn _get_style(frag: &DocumentFragment) -> CssStyleDeclaration {
        frag.first_child()
            .unwrap()
            .dyn_into::<HtmlElement>()
            .unwrap()
            .style()
    }

    // STYLING TESTS

    #[wasm_bindgen_test]
    fn set_style() {
        let st = &style! {"height": "5px"};
        let frag = html!(<p st>"text"</p>);
        let st_child = _get_style(&frag);
        assert_eq!(st_child.get_property_value("height").as_deref(), Ok("5px"));
    }

    #[wasm_bindgen_test]
    fn set_2_styles() {
        let st = &style! { "height": 5, "opacity": 0.9 };
        let frag = html!(<img st/>);
        let st_child = _get_style(&frag);
        assert_eq!(st_child.get_property_value("opacity").as_deref(), Ok("0.9"));
    }

    // TEMPLATING TESTS

    #[wasm_bindgen_test]
    async fn template_change_style() {
        let opacity = Cell::new(0.9);
        let signal = signal!(@sync || {
            if opacity.get() > 0.5 {
                opacity.set(0.1);
            } else {
                opacity.set(0.9);
            }
            style! { "opacity": (opacity.get()) }
        });

        let frag = html!(<img style="opacity: 0.2;" {signal.clone()}/>);
        let st_child = _get_style(&frag);
        assert_eq!(st_child.get_property_value("opacity").as_deref(), Ok("0.1"));

        // re-run and check that is changing the style
        signal.trigger();
        yield_ev(1).await;
        let st_child = _get_style(&frag);
        assert_eq!(st_child.get_property_value("opacity").as_deref(), Ok("0.9"));
    }

    #[wasm_bindgen_test]
    async fn template_remove_style() {
        let exec = Cell::new(true);
        let signal = signal!(@sync || {
            if exec.get() {
                exec.set(false);
                style! { "opacity": "0.1" }
            } else {
                style! { "opacity": "" }
            }
        });

        let frag = html!(<img {signal.clone()}/>);
        let st_child = _get_style(&frag);
        assert_eq!(st_child.get_property_value("opacity").as_deref(), Ok("0.1"));

        // re-run and check that is changing the style
        signal.trigger();
        yield_ev(1).await;
        let st_child = _get_style(&frag);
        assert_eq!(st_child.get_property_value("opacity").as_deref(), Ok(""));
    }

    #[wasm_bindgen_test]
    async fn template_add_style() {
        let exec = Cell::new(true);
        let signal = signal!(@sync || {
            if exec.get() {
                exec.set(false);
                style! { "opacity": "0.1" }
            } else {
                style! { "height": "4px" }
            }
        });

        let frag = html!(<img {signal.clone()}/>);
        let st_child = _get_style(&frag);
        assert_eq!(st_child.get_property_value("opacity").as_deref(), Ok("0.1"));
        assert_eq!(st_child.get_property_value("height").as_deref(), Ok(""));

        // re-run and check that is changing the style
        signal.trigger();
        yield_ev(1).await;
        let st_child = _get_style(&frag);
        assert_eq!(st_child.get_property_value("opacity").as_deref(), Ok("0.1"));
        assert_eq!(st_child.get_property_value("height").as_deref(), Ok("4px"));
    }
}

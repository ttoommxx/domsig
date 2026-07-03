use std::{borrow::Cow, collections::HashMap};

use wasm_bindgen::{JsCast, prelude::JsValue};
use web_sys::{Element, HtmlElement, console, js_sys::WeakRef};

use crate::{
    signals::{_SignalAsync, _SignalSync, Signal, signal},
    templates::ParseAttrExpr,
    utils::add_element_lifecycle,
};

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

// Parse signal holding a style

macro_rules! impl_ParseAttrExpr_signal {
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
    impl_ParseAttrExpr_signal!();
}

impl<F, I> ParseAttrExpr for Signal<Style, F, _SignalAsync<I>>
where
    F: AsyncFn(I) -> Style + 'static,
    I: 'static,
{
    impl_ParseAttrExpr_signal!();
}

//////////////////////////////////////////////////////////// Tests

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use wasm_bindgen::JsCast;
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};
    use web_sys::{CssStyleDeclaration, HtmlElement, Node};

    use crate::{
        signals::signal,
        templates::{html, style},
        utils::tests::{generate_div, yield_ev},
    };

    wasm_bindgen_test_configure!(run_in_browser);

    fn _style_first_child(frag: &Node) -> CssStyleDeclaration {
        frag.first_child()
            .unwrap()
            .dyn_into::<HtmlElement>()
            .unwrap()
            .style()
    }

    // Macro

    #[wasm_bindgen_test]
    fn set_style() {
        let st = &style! {"height": "5px"};
        let frag = html!(<p st>"text"</p>);
        let st_child = _style_first_child(&frag);
        assert_eq!(st_child.get_property_value("height").as_deref(), Ok("5px"));
    }

    #[wasm_bindgen_test]
    fn set_2_styles() {
        let st = &style! { "height": 5, "opacity": 0.9 };
        let frag = html!(<img st/>);
        let st_child = _style_first_child(&frag);
        assert_eq!(st_child.get_property_value("opacity").as_deref(), Ok("0.9"));
    }

    // Templates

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
        let st_child = _style_first_child(&frag);
        assert_eq!(st_child.get_property_value("opacity").as_deref(), Ok("0.1"));

        // re-run and check that is changing the style
        signal.trigger();
        yield_ev(1).await;
        let st_child = _style_first_child(&frag);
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
        let st_child = _style_first_child(&frag);
        assert_eq!(st_child.get_property_value("opacity").as_deref(), Ok("0.1"));

        // re-run and check that is changing the style
        signal.trigger();
        yield_ev(1).await;
        let st_child = _style_first_child(&frag);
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
        let st_child = _style_first_child(&frag);
        assert_eq!(st_child.get_property_value("opacity").as_deref(), Ok("0.1"));
        assert_eq!(st_child.get_property_value("height").as_deref(), Ok(""));

        // re-run and check that is changing the style
        signal.trigger();
        yield_ev(1).await;
        let st_child = _style_first_child(&frag);
        assert_eq!(st_child.get_property_value("opacity").as_deref(), Ok("0.1"));
        assert_eq!(st_child.get_property_value("height").as_deref(), Ok("4px"));
    }

    // Signals

    #[wasm_bindgen_test]
    async fn signal_style() {
        let style_signal = signal!(@sync 0.2 => |value: f32| style!{ opacity: value });
        let frag = html!(<p { style_signal.clone() }>"ciao"</p>);

        // create a div and append the node
        let div = generate_div();
        div.append_child(&frag).unwrap();

        // wait one tick because of the signal scheduler
        yield_ev(1).await;

        style_signal.run(0.8);
        yield_ev(1).await;

        let st_child = _style_first_child(&div);
        assert_eq!(st_child.get_property_value("opacity").as_deref(), Ok("0.8"));
    }
}

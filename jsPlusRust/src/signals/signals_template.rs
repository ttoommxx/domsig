use wasm_bindgen::prelude::JsValue;
use web_sys::{Element, console};

use crate::{
    signal,
    signals::{_RootSignalAsync, _RootSignalSync, _SignalAsync, _SignalSync, Signal},
    template::ParseAttr,
};

//////////////////////////////////////////////////////////// Templating

macro_rules! _impl_ParseAttr_adapt {
    () => {
        fn adapt(self, node: &Element, attr: &str) -> Result<(), JsValue> {
            // create a new signal that changes the value of the attribute at need
            let node_clone = node.clone();
            let attr_clone = attr.to_string();
            signal!(@s
                |v: &str| {
                    if let Err(e) = node_clone.set_attribute(attr_clone.as_str(), v) {
                        console::error_1(&e);
                    }
                },
                self
            );
            Ok(())
        }
    };
}

impl<F> ParseAttr for Signal<String, F, _SignalSync>
where
    F: Fn() -> String + 'static,
{
    _impl_ParseAttr_adapt!();
}

impl<F, I> ParseAttr for Signal<String, F, (_RootSignalSync, I)>
where
    F: Fn(I) -> String + 'static,
    I: 'static,
{
    _impl_ParseAttr_adapt!();
}

impl<F> ParseAttr for Signal<String, F, _SignalAsync>
where
    F: AsyncFn() -> String + 'static,
{
    _impl_ParseAttr_adapt!();
}

impl<F, I> ParseAttr for Signal<String, F, (_RootSignalAsync, I)>
where
    F: AsyncFn(I) -> String + 'static,
    I: 'static,
{
    _impl_ParseAttr_adapt!();
}

//////////////////////////////////////////////////////////// Tests

#[cfg(test)]
mod tests {
    use wasm_bindgen::JsCast;
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};
    use web_sys::HtmlElement;

    use crate::{
        html, signal,
        signals::Signal,
        utils::{push_macroqueue, yield_ev},
    };

    wasm_bindgen_test_configure!(run_in_browser);

    // TEMPLATING

    #[wasm_bindgen_test]
    fn root_sync() {
        let signal = Signal::root(|t| format!("{t}px"), 9);
        let frag = html!(<p height=signal>"text"</p>);
        let first_child: HtmlElement = frag.first_child().unwrap().dyn_into().unwrap();
        let text = first_child.get_attribute("height");
        assert_eq!(text.as_deref(), Some("9px"));
    }

    #[wasm_bindgen_test]
    async fn root_async() {
        let mut signal = Signal::async_root(async |t| format!("{t}px"), 9).await;
        let _signal = signal.clone();
        let frag = html!(<p height=_signal>"text"</p>);
        let first_child: HtmlElement = frag.first_child().unwrap().dyn_into().unwrap();

        assert_eq!(first_child.get_attribute("height").as_deref(), Some("9px"));
        signal.run(10).await;
        yield_ev(1).await;
        assert_eq!(first_child.get_attribute("height").as_deref(), Some("10px"));
    }

    #[wasm_bindgen_test]
    async fn root_multiple() {
        let mut signal = Signal::async_root(async |t| t * 2, 2).await;
        let _signal = signal.clone();
        let signal2 = signal!(@a async |s| format!("{s}px"), _signal);
        let frag = html!(<p width=signal2>"text"</p>);
        let first_child: HtmlElement = frag.first_child().unwrap().dyn_into().unwrap();

        assert_eq!(first_child.get_attribute("width").as_deref(), Some("4px"));
        signal.run(10).await;
        yield_ev(1).await;
        assert_eq!(first_child.get_attribute("width").as_deref(), Some("20px"));
    }
}

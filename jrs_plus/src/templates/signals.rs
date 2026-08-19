use std::borrow::Cow;

use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Comment, Element, HtmlElement, Node, js_sys::WeakRef};

use crate::{
    __console_debug,
    signals::{Signal, TypeAsyncSignal, TypeSignal, signal},
    templates::{Ctx, ParseAttr, ParseAttrExpr, ParseNode, Style},
    utils::doc,
};

//////////////////////////////////////////////////////////// Parse attribute

fn adapt_signal_string<I, F, N, T>(
    signal: Signal<I, F, N, T>,
    node: &Element,
    attr: &str,
    ctx: &mut Ctx,
) -> Result<(), JsValue>
where
    N: AsRef<str> + 'static,
    F: 'static,
    I: 'static,
    T: 'static,
{
    // create a new signal that changes the value of the attribute at need
    let weak_node = WeakRef::new(node);
    let attr_str = attr.to_string();

    let signal_attribute = signal!(
        |v: &N| {
            if let Some(node) = weak_node.deref() {
                if let Err(_e) = node.set_attribute(attr_str.as_str(), v.as_ref()) {
                    __console_debug!(warn, format!("Failed to add attribute: {}", attr_str), _e);
                }
            }
        },
        signal
    );

    // register the signal to the node lifecycle
    ctx.register_value(signal_attribute);
    Ok(())
}

macro_rules! impl_ParseAttr_adapt_per_type {
    ($t:ty) => {
        impl<F, I> ParseAttr<TypeSignal> for Signal<I, F, $t, TypeSignal>
        where
            F: Fn(I) -> $t + 'static,
            I: 'static,
        {
            fn adapt(self, node: &Element, attr: &str, ctx: &mut Ctx) -> Result<(), JsValue> {
                adapt_signal_string(self, node, attr, ctx)
            }
        }

        impl<F, I> ParseAttr<TypeAsyncSignal> for Signal<I, F, $t, TypeAsyncSignal>
        where
            F: AsyncFn(I) -> $t + 'static,
            I: 'static,
        {
            fn adapt(self, node: &Element, attr: &str, ctx: &mut Ctx) -> Result<(), JsValue> {
                adapt_signal_string(self, node, attr, ctx)
            }
        }
    };
}

impl_ParseAttr_adapt_per_type!(String);
impl_ParseAttr_adapt_per_type!(Cow<'static, str>);
impl_ParseAttr_adapt_per_type!(&'static str);

//////////////////////////////////////////////////////////// Parse node

/// Internal function of signals that resolve to nodes.
///
/// Return the state of success of the resolver.
fn resolve_signal(
    new_node: &Node,
    weak_start: &WeakRef<Comment>,
    weak_end: &WeakRef<Comment>,
    weak_parent: &WeakRef<Node>,
) -> Option<()> {
    let comment_start = weak_start.deref()?;
    let comment_end: Node = weak_end.deref()?.into();
    let parent = weak_parent.deref()?;

    // step 0: establish the invariant that the parent is correct
    if parent != comment_start.parent_node()? {
        return None;
    }

    // step 1: remove everything between start and end
    loop {
        // if the next sibling is missing or is equal to next, we stop!
        let next_sibling = comment_start.next_sibling()?;
        if next_sibling == comment_end {
            break;
        }
        if let Err(_e) = parent.remove_child(&next_sibling) {
            __console_debug!(error, _e);
            return None;
        };
    }

    // step 2: add the new node
    if let Err(_e) = comment_start.after_with_node_1(new_node) {
        __console_debug!(error, _e);
        return None;
    }

    Some(())
}

fn adapt_signal_node<I, F, N, T>(
    signal: Signal<I, F, N, T>,
    node: &Node,
    ctx: &mut Ctx,
) -> Result<(), JsValue>
where
    F: 'static,
    I: 'static,
    T: 'static,
    N: AsRef<Node> + 'static,
{
    let comment_start = doc()?.create_comment("[");
    let comment_end = doc()?.create_comment("]");
    node.append_child(&comment_start)?;
    node.append_child(&comment_end)?;

    let weak_parent = WeakRef::new(node);
    let weak_start = WeakRef::new(&comment_start);
    let weak_end = WeakRef::new(&comment_end);

    let signal_node = signal!(
        |new_node: &N| {
            if resolve_signal(new_node.as_ref(), &weak_start, &weak_end, &weak_parent).is_none() {
                __console_debug!(error, "Failed to register a new node");
            }
        },
        signal
    );

    // register the signal to the node lifecycle
    ctx.register_value(signal_node);
    Ok(())
}

impl<F, I, N> ParseNode for Signal<I, F, N, TypeSignal>
where
    F: Fn(I) -> N + 'static,
    I: 'static,
    N: AsRef<Node> + 'static,
{
    fn adapt(self, node: &Node, ctx: &mut Ctx) -> Result<(), JsValue> {
        adapt_signal_node(self, node, ctx)
    }
}

impl<F, I, N> ParseNode for Signal<I, F, N, TypeAsyncSignal>
where
    F: AsyncFn(I) -> N + 'static,
    I: 'static,
    N: AsRef<Node> + 'static,
{
    fn adapt(self, node: &Node, ctx: &mut Ctx) -> Result<(), JsValue> {
        adapt_signal_node(self, node, ctx)
    }
}

//////////////////////////////////////////////////////////// Style

fn adapt_signal_style<I, F, T>(
    signal: Signal<I, F, Style, T>,
    node: &Element,
    ctx: &mut Ctx,
) -> Result<(), JsValue>
where
    F: 'static,
    I: 'static,
    T: 'static,
{
    let node = node.clone().dyn_into::<HtmlElement>()?;
    let weak_node = WeakRef::new(&node);

    let signal_style = signal!(
        |sig_style: &Style| {
            if let Some(node) = weak_node.deref() {
                let node_style = node.style();
                for (property, value) in sig_style.iter() {
                    if let Err(_e) = node_style.set_property(property, value) {
                        __console_debug!(
                            warn,
                            format!("Failed to add style property: {} = {}", property, value),
                            _e
                        );
                    }
                }
            }
        },
        signal
    );

    ctx.register_value(signal_style);
    Ok(())
}

impl<F, I> ParseAttrExpr<Signal<I, F, Style, TypeSignal>> for Signal<I, F, Style, TypeSignal>
where
    F: Fn(I) -> Style + 'static,
    I: 'static,
{
    fn adapt(self, node: &Element, ctx: &mut Ctx) -> Result<(), JsValue> {
        adapt_signal_style(self, node, ctx)
    }
}

impl<F, I> ParseAttrExpr<Signal<I, F, Style, TypeAsyncSignal>>
    for Signal<I, F, Style, TypeAsyncSignal>
where
    F: AsyncFn(I) -> Style + 'static,
    I: 'static,
{
    fn adapt(self, node: &Element, ctx: &mut Ctx) -> Result<(), JsValue> {
        adapt_signal_style(self, node, ctx)
    }
}

//////////////////////////////////////////////////////////// Tests

#[cfg(test)]
mod tests {
    use std::{assert_matches, cell::Cell};

    use wasm_bindgen::JsCast;
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};
    use web_sys::{Element, HtmlElement};

    use crate::{
        signals::{async_signal, signal},
        templates::{html, style},
        utils::{
            doc,
            tests::{ListChildren, generate_div, style_first_child, yield_ev},
        },
    };

    wasm_bindgen_test_configure!(run_in_browser);

    // Attributes

    #[wasm_bindgen_test]
    fn root_sync() {
        let signal = signal!(9 => |t| format!("{t}px"));
        let frag = html!(<p height={ signal }>"text"</p>);
        let first_child: HtmlElement = frag.first_child().unwrap().dyn_into().unwrap();
        let text = first_child.get_attribute("height");
        assert_eq!(text.as_deref(), Some("9px"));
    }

    #[wasm_bindgen_test]
    async fn root_async() {
        let signal = async_signal!(9 => async |t| format!("{t}px")).await;
        let frag = html!(<p height={ signal.clone() }>"text"</p>);
        let first_child: HtmlElement = frag.first_child().unwrap().dyn_into().unwrap();

        assert_eq!(first_child.get_attribute("height").as_deref(), Some("9px"));
        signal.run(10).await;
        assert_eq!(first_child.get_attribute("height").as_deref(), Some("10px"));
    }

    #[wasm_bindgen_test]
    async fn root_multiple() {
        let signal = async_signal!(2 => async |t| t * 2).await;
        let signal2 = async_signal!(async |s| format!("{s}px"), signal).await;
        let frag = html!(<p width={ signal2 }>"text"</p>);
        let first_child: HtmlElement = frag.first_child().unwrap().dyn_into().unwrap();

        assert_eq!(first_child.get_attribute("width").as_deref(), Some("4px"));
        signal.run(10).await;
        yield_ev(1).await;
        assert_eq!(first_child.get_attribute("width").as_deref(), Some("20px"));
    }

    // Attributes

    #[wasm_bindgen_test]
    async fn signal_id_attribute() {
        let signal = signal!("random1" => |id| id);
        let frag = html!(<p id={ signal.clone() }>"found you"</p>);
        generate_div().append_child(&frag).unwrap();

        let res = doc().unwrap().query_selector("#random1");
        assert_matches!(res, Ok(Some(_)));
        let res = res.unwrap().unwrap();

        assert_eq!(res.text_content().as_deref(), Some("found you"));
    }

    // Nodes

    #[wasm_bindgen_test]
    async fn signal_node() {
        let signal = signal!("one" => |text| html!(<p>{text}</p>));
        let frag = html!(<div>{ signal.clone() }</div>);
        let div = generate_div();
        div.append_child(&frag).unwrap();

        // override div with the nested div
        let div = div.first_child().unwrap();

        // the structure is: <comment/>, <p>test</p>, <comment/>, <jsconnect/>
        let elements = div.list_children();
        assert_eq!(elements.len(), 4);

        let p: Element = elements.get(1).unwrap().clone().dyn_into().unwrap();
        assert_eq!(p.tag_name(), "P");
        assert_eq!(p.text_content().as_deref(), Some("one"));

        // change the signal output and re-run the checks
        signal.run("two");
        let elements = div.list_children();
        assert_eq!(elements.len(), 4);

        let p: Element = elements.get(1).unwrap().clone().dyn_into().unwrap();
        assert_eq!(p.tag_name(), "P");
        assert_eq!(p.text_content().as_deref(), Some("two"));
    }

    // Style

    #[wasm_bindgen_test]
    async fn template_change_style() {
        let opacity = Cell::new(0.9);
        let signal = signal!(|| {
            if opacity.get() > 0.5 {
                opacity.set(0.1);
            } else {
                opacity.set(0.9);
            }
            style! { "opacity": (opacity.get()) }
        });

        let frag = html!(<img style="opacity: 0.2;" { signal.clone() }/>);
        let st_child = style_first_child(&frag);
        assert_eq!(st_child.get_property_value("opacity").as_deref(), Ok("0.1"));

        // re-run and check that is changing the style
        signal.trigger();
        let st_child = style_first_child(&frag);
        assert_eq!(st_child.get_property_value("opacity").as_deref(), Ok("0.9"));
    }

    #[wasm_bindgen_test]
    async fn template_remove_style() {
        let exec = Cell::new(true);
        let signal = signal!(|| {
            if exec.get() {
                exec.set(false);
                style! { "opacity": "0.1" }
            } else {
                style! { "opacity": "" }
            }
        });

        let frag = html!(<img { signal.clone() }/>);
        let st_child = style_first_child(&frag);
        assert_eq!(st_child.get_property_value("opacity").as_deref(), Ok("0.1"));

        // re-run and check that is changing the style
        signal.trigger();
        let st_child = style_first_child(&frag);
        assert_eq!(st_child.get_property_value("opacity").as_deref(), Ok(""));
    }

    #[wasm_bindgen_test]
    async fn template_add_style() {
        let exec = Cell::new(true);
        let signal = signal!(|| {
            if exec.get() {
                exec.set(false);
                style! { "opacity": "0.1" }
            } else {
                style! { "height": "4px" }
            }
        });

        let frag = html!(<img { signal.clone() }/>);
        let st_child = style_first_child(&frag);
        assert_eq!(st_child.get_property_value("opacity").as_deref(), Ok("0.1"));
        assert_eq!(st_child.get_property_value("height").as_deref(), Ok(""));

        // re-run and check that is changing the style
        signal.trigger();
        let st_child = style_first_child(&frag);
        assert_eq!(st_child.get_property_value("opacity").as_deref(), Ok("0.1"));
        assert_eq!(st_child.get_property_value("height").as_deref(), Ok("4px"));
    }

    // Signals

    #[wasm_bindgen_test]
    async fn signal_style() {
        let style_signal = signal!(0.2 => |value: f32| style!{ opacity: value });
        let frag = html!(<p { style_signal.clone() }>"ciao"</p>);

        // create a div and append the node
        let div = generate_div();
        div.append_child(&frag).unwrap();

        style_signal.run(0.8);

        let st_child = style_first_child(&div);
        assert_eq!(st_child.get_property_value("opacity").as_deref(), Ok("0.8"));
    }
}

use std::borrow::Cow;

use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Comment, DocumentFragment, Element, HtmlElement, Node, console, js_sys::WeakRef};

use crate::{
    signals::{AsyncSignal, Signal, SyncSignal, signal},
    templates::{Ctx, ParseAttrCtx, ParseAttrExprCtx, ParseNodeCtx, Style},
    utils::doc,
};

//////////////////////////////////////////////////////////// Parse attribute

macro_rules! impl_ParseAttrCtx_adapt {
    () => {
        fn adapt(self, node: &Element, attr: &str, ctx: &mut Ctx) -> Result<(), JsValue> {
            // create a new signal that changes the value of the attribute at need
            let weak_node = WeakRef::new(node);
            let attr_str = attr.to_string();

            let signal = signal!(
                |v: &str| {
                    if let Some(node) = weak_node.deref() {
                        if let Err(e) = node.set_attribute(attr_str.as_str(), v) {
                            console::error_1(&e);
                        }
                    }
                },
                self
            );

            // register the signal to the node lifecycle
            ctx.register_value(signal);
            Ok(())
        }
    };
}

macro_rules! impl_ParseAttrCtx_adapt_per_type {
    ($t:ty) => {
        impl<F, I> ParseAttrCtx for Signal<I, F, $t, SyncSignal>
        where
            F: Fn(I) -> $t + 'static,
            I: 'static,
        {
            impl_ParseAttrCtx_adapt!();
        }

        impl<F, I> ParseAttrCtx for Signal<I, F, $t, AsyncSignal>
        where
            F: AsyncFn(I) -> $t + 'static,
            I: 'static,
        {
            impl_ParseAttrCtx_adapt!();
        }
    };
}

impl_ParseAttrCtx_adapt_per_type!(String);
impl_ParseAttrCtx_adapt_per_type!(Cow<'static, str>);
impl_ParseAttrCtx_adapt_per_type!(&'static str);

//////////////////////////////////////////////////////////// Parse node

/// Internal function of signals that resolve to nodes
fn resolve_signal(
    new_node: &Node,
    weak_start: &WeakRef<Comment>,
    weak_end: &WeakRef<Comment>,
    weak_node: &WeakRef<Node>,
) -> Option<()> {
    let comment_start = weak_start.deref()?;
    let comment_end = weak_end.deref().map(Node::from)?;
    let parent = weak_node.deref()?;

    // step 1: remove everything between start and end
    loop {
        // if the next sibling is missing or is equal to next, we stop!
        let next_sibling = comment_start.next_sibling()?;
        if next_sibling == comment_end {
            break;
        }
        if let Err(e) = parent.remove_child(&next_sibling) {
            console::error_1(&e);
            return None;
        }
    }

    // step 2: add the new node
    if let Err(e) = comment_start.after_with_node_1(new_node) {
        console::error_1(&e);
        return None;
    }

    None
}

macro_rules! impl_ParseNodeCtx_adapt {
    () => {
        fn adapt(self, node: &Node, ctx: &mut Ctx) -> Result<(), JsValue> {
            let comment_start = doc()?.create_comment("[");
            let comment_end = doc()?.create_comment("]");
            node.append_child(&comment_start)?;
            node.append_child(&comment_end)?;

            let weak_node = WeakRef::new(node);
            let weak_start = WeakRef::new(&comment_start);
            let weak_end = WeakRef::new(&comment_end);

            let signal = signal!(
                |new_node: &Node| {
                    // we don't care of expanding the result here
                    resolve_signal(new_node, &weak_start, &weak_end, &weak_node);
                },
                self
            );

            // register the signal to the node lifecycle
            ctx.register_value(signal);
            Ok(())
        }
    };
}

macro_rules! impl_ParseNodeCtx_nodes {
    ($t:ty) => {
        impl<F, I> ParseNodeCtx for Signal<I, F, $t, SyncSignal>
        where
            F: Fn(I) -> $t + 'static,
            I: 'static,
        {
            impl_ParseNodeCtx_adapt!();
        }

        impl<F, I> ParseNodeCtx for Signal<I, F, $t, AsyncSignal>
        where
            F: AsyncFn(I) -> $t + 'static,
            I: 'static,
        {
            impl_ParseNodeCtx_adapt!();
        }
    };
}

impl_ParseNodeCtx_nodes!(Node);
impl_ParseNodeCtx_nodes!(DocumentFragment);
impl_ParseNodeCtx_nodes!(Element);

//////////////////////////////////////////////////////////// Style

macro_rules! impl_ParseAttrExprCtx_signal {
    () => {
        fn adapt(self, node: &Element, ctx: &mut Ctx) -> Result<(), JsValue> {
            let node = node.clone().dyn_into::<HtmlElement>()?;
            let weak_node = WeakRef::new(&node);

            let signal = signal!(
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

            ctx.register_value(signal);
            Ok(())
        }
    };
}

impl<F, I> ParseAttrExprCtx for Signal<I, F, Style, SyncSignal>
where
    F: Fn(I) -> Style + 'static,
    I: 'static,
{
    impl_ParseAttrExprCtx_signal!();
}

impl<F, I> ParseAttrExprCtx for Signal<I, F, Style, AsyncSignal>
where
    F: AsyncFn(I) -> Style + 'static,
    I: 'static,
{
    impl_ParseAttrExprCtx_signal!();
}

//////////////////////////////////////////////////////////// Tests

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use wasm_bindgen::JsCast;
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};
    use web_sys::{Element, HtmlElement};

    use crate::{
        signals::{Scheduler, signal},
        templates::{Ctx, html, style},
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
        let ctx = &mut Ctx::new();
        let frag = html!(ctx => <p height=signal>"text"</p>);
        let first_child: HtmlElement = frag.first_child().unwrap().dyn_into().unwrap();
        let text = first_child.get_attribute("height");
        assert_eq!(text.as_deref(), Some("9px"));
    }

    #[wasm_bindgen_test]
    async fn root_async() {
        let signal = signal!(@async 9 => async |t| format!("{t}px")).await;
        let _signal = signal.clone();
        let ctx = &mut Ctx::new();
        let frag = html!(ctx => <p height=_signal>"text"</p>);
        let first_child: HtmlElement = frag.first_child().unwrap().dyn_into().unwrap();

        assert_eq!(first_child.get_attribute("height").as_deref(), Some("9px"));
        Scheduler::run(async |sched: &Scheduler| signal.run(10, sched).await).await;
        assert_eq!(first_child.get_attribute("height").as_deref(), Some("10px"));
    }

    #[wasm_bindgen_test]
    async fn root_multiple() {
        let signal = signal!(@async 2 => async |t| t * 2).await;
        let _signal = signal.clone();
        let signal2 = signal!(@async async |s| format!("{s}px"), _signal).await;
        let ctx = &mut Ctx::new();
        let frag = html!(ctx => <p width=signal2>"text"</p>);
        let first_child: HtmlElement = frag.first_child().unwrap().dyn_into().unwrap();

        assert_eq!(first_child.get_attribute("width").as_deref(), Some("4px"));
        Scheduler::run(async |sched: &Scheduler| signal.run(10, sched).await).await;
        yield_ev(1).await;
        assert_eq!(first_child.get_attribute("width").as_deref(), Some("20px"));
    }

    // Attributes

    #[wasm_bindgen_test]
    async fn signal_id_attribute() {
        let signal = signal!("random1" => |id| id);
        let ctx = &mut Ctx::new();
        let frag = html!(ctx => <p id={ signal.clone() }>"found you"</p>);
        generate_div().append_child(&frag).unwrap();

        let res = doc().unwrap().query_selector("#random1");
        assert!(matches!(res, Ok(Some(_))));
        let res = res.unwrap().unwrap();

        assert_eq!(res.text_content().as_deref(), Some("found you"));
    }

    // Nodes

    #[wasm_bindgen_test]
    async fn signal_node() {
        let signal = signal!("one" => |text| html!(<p>text</p>));
        let ctx = &mut Ctx::new();
        let frag = html!(ctx => <div>{ signal.clone() }</div>);
        let div = generate_div();
        div.append_child(&frag).unwrap();

        // override div with the nested div
        let div = div.first_child().unwrap();

        // the structure is: comment, node1, node2, ..., comment
        let elements = div.list_children();
        assert_eq!(elements.len(), 3);

        let p: Element = elements.get(1).unwrap().clone().dyn_into().unwrap();
        assert_eq!(p.tag_name(), "P");
        assert_eq!(p.text_content().as_deref(), Some("one"));

        // change the signal output and re-run the checks
        Scheduler::run(|sched: &Scheduler| signal.run("two", sched));
        let elements = div.list_children();
        assert_eq!(elements.len(), 3);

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

        let ctx = &mut Ctx::new();
        let frag = html!(ctx => <img style="opacity: 0.2;" {signal.clone()}/>);
        let st_child = style_first_child(&frag);
        assert_eq!(st_child.get_property_value("opacity").as_deref(), Ok("0.1"));

        // re-run and check that is changing the style
        Scheduler::run(|sched: &Scheduler| signal.trigger(sched));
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

        let ctx = &mut Ctx::new();
        let frag = html!(ctx => <img { signal.clone() }/>);
        let st_child = style_first_child(&frag);
        assert_eq!(st_child.get_property_value("opacity").as_deref(), Ok("0.1"));

        // re-run and check that is changing the style
        Scheduler::run(|sched: &Scheduler| signal.trigger(sched));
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

        let ctx = &mut Ctx::new();
        let frag = html!(ctx => <img {signal.clone()}/>);
        let st_child = style_first_child(&frag);
        assert_eq!(st_child.get_property_value("opacity").as_deref(), Ok("0.1"));
        assert_eq!(st_child.get_property_value("height").as_deref(), Ok(""));

        // re-run and check that is changing the style
        Scheduler::run(|sched: &Scheduler| signal.trigger(sched));
        let st_child = style_first_child(&frag);
        assert_eq!(st_child.get_property_value("opacity").as_deref(), Ok("0.1"));
        assert_eq!(st_child.get_property_value("height").as_deref(), Ok("4px"));
    }

    // Signals

    #[wasm_bindgen_test]
    async fn signal_style() {
        let style_signal = signal!(0.2 => |value: f32| style!{ opacity: value });
        let ctx = &mut Ctx::new();
        let frag = html!(ctx => <p { style_signal.clone() }>"ciao"</p>);

        // create a div and append the node
        let div = generate_div();
        div.append_child(&frag).unwrap();

        Scheduler::run(|sched: &Scheduler| style_signal.run(0.8, sched));

        let st_child = style_first_child(&div);
        assert_eq!(st_child.get_property_value("opacity").as_deref(), Ok("0.8"));
    }
}

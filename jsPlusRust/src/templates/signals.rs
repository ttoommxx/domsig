use std::borrow::Cow;

use wasm_bindgen::prelude::JsValue;
use web_sys::{Comment, DocumentFragment, Element, Node, console, js_sys::WeakRef};

use crate::{
    ParseNode,
    signals::{_SignalAsync, _SignalSync, Signal, signal},
    templates::ParseAttr,
    utils::{add_element_lifecycle, doc},
};

//////////////////////////////////////////////////////////// Parse attribute

macro_rules! impl_ParseAttr_adapt {
    () => {
        fn adapt(self, node: &Element, attr: &str) -> Result<(), JsValue> {
            // create a new signal that changes the value of the attribute at need
            let weak_node = WeakRef::new(node);
            let attr_str = attr.to_string();

            let signal = signal!(@sync |v: &str| {
                if let Some(node) = weak_node.deref() {
                    if let Err(e) = node.set_attribute(attr_str.as_str(), v) {
                        console::error_1(&e);
                    }
                }
            }, self);

            // register the signal to the node lifecycle
            add_element_lifecycle(node, signal)?;
            Ok(())
        }
    };
}

macro_rules! impl_ParseAttr_adapt_per_type {
    ($t:ty) => {
        impl<F, I> ParseAttr for Signal<$t, F, _SignalSync<I>>
        where
            F: Fn(I) -> $t + 'static,
            I: 'static,
        {
            impl_ParseAttr_adapt!();
        }

        impl<F, I> ParseAttr for Signal<$t, F, _SignalAsync<I>>
        where
            F: AsyncFn(I) -> $t + 'static,
            I: 'static,
        {
            impl_ParseAttr_adapt!();
        }
    };
}

impl_ParseAttr_adapt_per_type!(String);
impl_ParseAttr_adapt_per_type!(Cow<'static, str>);
impl_ParseAttr_adapt_per_type!(&'static str);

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

macro_rules! impl_ParseNode_adapt {
    () => {
        fn adapt(self, node: &Node) -> Result<(), JsValue> {
            let comment_start = doc().create_comment("[");
            let comment_end = doc().create_comment("]");
            node.append_child(&comment_start)?;
            node.append_child(&comment_end)?;

            let weak_node = WeakRef::new(node);
            let weak_start = WeakRef::new(&comment_start);
            let weak_end = WeakRef::new(&comment_end);

            let signal = signal!(@sync |new_node: &Node| {
                // we don't care of expanding the result here
                resolve_signal(new_node, &weak_start, &weak_end, &weak_node);
            }, self);

            // register the signal to the node lifecycle
            add_element_lifecycle(node, signal)?;
            Ok(())
        }
    };
}

macro_rules! impl_ParseNode_nodes {
    ($t:ty) => {
        impl<F, I> ParseNode for Signal<$t, F, _SignalSync<I>>
        where
            F: Fn(I) -> $t + 'static,
            I: 'static,
        {
            impl_ParseNode_adapt!();
        }

        impl<F, I> ParseNode for Signal<$t, F, _SignalAsync<I>>
        where
            F: AsyncFn(I) -> $t + 'static,
            I: 'static,
        {
            impl_ParseNode_adapt!();
        }
    };
}

impl_ParseNode_nodes!(Node);
impl_ParseNode_nodes!(DocumentFragment);
impl_ParseNode_nodes!(Element);

//////////////////////////////////////////////////////////// Tests

#[cfg(test)]
mod tests {
    use wasm_bindgen::JsCast;
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};
    use web_sys::{Element, HtmlElement};

    use crate::{
        signals::signal,
        templates::html,
        utils::{
            doc,
            tests::{ListChildren, generate_div, yield_ev},
        },
    };

    wasm_bindgen_test_configure!(run_in_browser);

    // Attributes

    #[wasm_bindgen_test]
    fn root_sync() {
        let signal = signal!(@sync 9 => |t| format!("{t}px"));
        let frag = html!(<p height=signal>"text"</p>);
        let first_child: HtmlElement = frag.first_child().unwrap().dyn_into().unwrap();
        let text = first_child.get_attribute("height");
        assert_eq!(text.as_deref(), Some("9px"));
    }

    #[wasm_bindgen_test]
    async fn root_async() {
        let signal = signal!(@async 9 => async |t| format!("{t}px")).await;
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
        let signal = signal!(@async 2 => async |t| t * 2).await;
        let _signal = signal.clone();
        let signal2 = signal!(@async async |s| format!("{s}px"), _signal).await;
        let frag = html!(<p width=signal2>"text"</p>);
        let first_child: HtmlElement = frag.first_child().unwrap().dyn_into().unwrap();

        assert_eq!(first_child.get_attribute("width").as_deref(), Some("4px"));
        signal.run(10).await;
        yield_ev(1).await;
        assert_eq!(first_child.get_attribute("width").as_deref(), Some("20px"));
    }

    // Attributes

    #[wasm_bindgen_test]
    async fn signal_id_attribute() {
        let signal = signal!(@sync "random1" => |id| id);
        let frag = html!(<p id={ signal.clone() }>"found you"</p>);
        generate_div().append_child(&frag).unwrap();

        yield_ev(1).await;

        let res = doc().query_selector("#random1");
        assert!(matches!(res, Ok(Some(_))));
        let res = res.unwrap().unwrap();

        assert_eq!(res.text_content().as_deref(), Some("found you"));
    }

    // Nodes

    #[wasm_bindgen_test]
    async fn signal_node() {
        let signal = signal!(@sync "one" => |text| html!(<p>text</p>));
        let frag = html!(<div>{ signal.clone() }</div>);
        let div = generate_div();
        div.append_child(&frag).unwrap();

        // override div with the nested div
        let div = div.first_child().unwrap();

        yield_ev(1).await;

        // the structure is: comment, node1, node2, ..., comment
        let elements = div.list_children();
        assert_eq!(elements.len(), 3);

        let p: Element = elements.get(1).unwrap().clone().dyn_into().unwrap();
        assert_eq!(p.tag_name(), "P");
        assert_eq!(p.text_content().as_deref(), Some("one"));

        // change the signal output and re-run the checks
        signal.run("two");
        yield_ev(1).await;

        let elements = div.list_children();
        assert_eq!(elements.len(), 3);

        let p: Element = elements.get(1).unwrap().clone().dyn_into().unwrap();
        assert_eq!(p.tag_name(), "P");
        assert_eq!(p.text_content().as_deref(), Some("two"));
    }
}

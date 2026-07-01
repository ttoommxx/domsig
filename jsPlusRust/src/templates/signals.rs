use wasm_bindgen::prelude::{JsCast, JsValue};
use web_sys::{Comment, Element, Node, console, js_sys::WeakRef};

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

impl<F, I> ParseAttr for Signal<String, F, _SignalSync<I>>
where
    F: Fn(I) -> String + 'static,
    I: 'static,
{
    impl_ParseAttr_adapt!();
}

impl<F, I> ParseAttr for Signal<String, F, _SignalAsync<I>>
where
    F: AsyncFn(I) -> String + 'static,
    I: 'static,
{
    impl_ParseAttr_adapt!();
}

//////////////////////////////////////////////////////////// Parse node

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

impl<F, I> ParseNode for Signal<Node, F, _SignalSync<I>>
where
    F: Fn(I) -> Node + 'static,
    I: 'static,
{
    impl_ParseNode_adapt!();
}

impl<F, I> ParseNode for Signal<Node, F, _SignalAsync<I>>
where
    F: AsyncFn(I) -> Node + 'static,
    I: 'static,
{
    impl_ParseNode_adapt!();
}

//////////////////////////////////////////////////////////// Tests

#[cfg(test)]
mod tests {
    use wasm_bindgen::JsCast;
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};
    use web_sys::HtmlElement;

    use crate::{signals::signal, templates::html, utils::tests::yield_ev};

    wasm_bindgen_test_configure!(run_in_browser);

    // Attributes

    #[wasm_bindgen_test]
    fn root_sync() {
        let signal = signal!(@root |t| format!("{t}px"), 9);
        let frag = html!(<p height=signal>"text"</p>);
        let first_child: HtmlElement = frag.first_child().unwrap().dyn_into().unwrap();
        let text = first_child.get_attribute("height");
        assert_eq!(text.as_deref(), Some("9px"));
    }

    #[wasm_bindgen_test]
    async fn root_async() {
        let signal = signal!(@aroot async |t| format!("{t}px"), 9).await;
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
        let signal = signal!(@aroot async |t| t * 2, 2).await;
        let _signal = signal.clone();
        let signal2 = signal!(@async async |s| format!("{s}px"), _signal).await;
        let frag = html!(<p width=signal2>"text"</p>);
        let first_child: HtmlElement = frag.first_child().unwrap().dyn_into().unwrap();

        assert_eq!(first_child.get_attribute("width").as_deref(), Some("4px"));
        signal.run(10).await;
        yield_ev(1).await;
        assert_eq!(first_child.get_attribute("width").as_deref(), Some("20px"));
    }

    // Nodes

    // TODO: do something here
}

use wasm_bindgen::JsValue;
use web_sys::{Comment, Node, js_sys::futures::spawn_local};

use crate::{
    __console_debug, doc,
    templates::{Ctx, ParseNode, try_html},
    utils::Task,
};

fn spawn_future_node<T>(future: Task<'static, T>) -> Result<Comment, JsValue>
where
    T: ParseNode + 'static,
{
    let doc = doc()?;
    let comment = doc.create_comment("promise-resolver");
    let comment_clone = comment.clone();

    spawn_local(async move {
        let value = future.await;
        // template the result and add it
        // the comment gets immediately attached and so it's safe to replace
        let res = try_html!(value).and_then(|n| comment_clone.replace_with_with_node_1(&n));
        if let Err(err) = res {
            __console_debug!(error, "Failed to template the html", err);
            comment_clone.remove();
        }
    });
    Ok(comment)
}

impl<T> ParseNode for Task<'static, T>
where
    T: ParseNode + 'static,
{
    fn adapt(self, node: &Node, _ctx: &mut Ctx) -> Result<(), JsValue> {
        let comment = spawn_future_node(self)?;
        node.append_child(&comment)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use futures::FutureExt;
    use wasm_bindgen::JsCast;
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};
    use web_sys::Element;

    use crate::{
        doc,
        templates::html,
        utils::tests::{ListChildren, generate_div, yield_ev},
    };

    wasm_bindgen_test_configure!(run_in_browser);

    // Promises

    #[wasm_bindgen_test]
    async fn promise_simple() {
        let frag = html!({ async { "ciao" }.boxed_local() });
        let div = generate_div();
        div.append_with_node_1(&frag).unwrap();

        yield_ev(1).await;

        assert_eq!(div.text_content().as_deref(), Some("ciao"));
    }

    #[wasm_bindgen_test]
    async fn promise_template() {
        // ideally this should be an array
        let elems = async { html!(<p>"ciao"</p> <div>"test"</div>) }.boxed_local();
        let frag = html!(elems);
        let div = generate_div();
        div.append_with_node_1(&frag).unwrap();

        yield_ev(1).await;

        let tags: Vec<_> = div
            .list_children()
            .into_iter()
            .map(|n| n.dyn_ref::<Element>().map(|t| t.tag_name()))
            .collect();

        assert_eq!(tags, [Some("P".into()), Some("DIV".into())]);
    }

    #[wasm_bindgen_test]
    async fn promise_node() {
        let elem = async { doc().unwrap().create_element("p").unwrap() }.boxed_local();
        let frag = html!(elem);
        let div = generate_div();
        div.append_with_node_1(&frag).unwrap();

        yield_ev(1).await;

        let tags: Vec<_> = div
            .list_children()
            .into_iter()
            .map(|n| n.dyn_ref::<Element>().map(|t| t.tag_name()))
            .collect();

        assert_eq!(tags, [Some("P".into())]);
    }

    #[wasm_bindgen_test]
    async fn promise_fail() {
        let res = async { Option::<String>::None }.boxed_local();
        let frag = html!(res);
        let div = generate_div();
        div.append_with_node_1(&frag).unwrap();

        yield_ev(1).await;

        assert_eq!(div.list_children().len(), 0);
    }

    #[wasm_bindgen_test]
    async fn promise_not_attach_dom() {
        let elem = async { doc().unwrap().create_element("p").unwrap() }.boxed_local();
        let frag = html!(elem);

        yield_ev(1).await;

        let tags: Vec<_> = frag
            .list_children()
            .into_iter()
            .map(|n| n.dyn_ref::<Element>().map(|t| t.tag_name()))
            .collect();

        assert_eq!(tags, [Some("P".into())]);
    }
}

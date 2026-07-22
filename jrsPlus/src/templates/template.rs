use std::any::type_name;

use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::ScopedClosure};
use web_sys::{
    DocumentFragment, Element, Event, Node, console,
    js_sys::{WeakRef, futures::spawn_local},
};

use crate::{
    templates::{Ctx, JsHtmlConnect},
    utils::{Task, doc},
};

//////////////////////////////////////////////////////////// Into Nodes

/// This is the version of ParseNode with Ctx
pub trait ParseNodeCtx {
    fn adapt(self, node: &Node, ctx: &mut Ctx) -> Result<(), JsValue>;
}

impl<N> ParseNodeCtx for N
where
    N: ParseNode,
{
    fn adapt(self, node: &Node, _ctx: &mut Ctx) -> Result<(), JsValue> {
        ParseNode::adapt(self, node)
    }
}

/// This trait is necessary for passing structs to the macro templating "H".
///
/// In order to be templatable, define this for generics Element and DocumentFragment.
pub trait ParseNode {
    /// This method is called during templating and either an Element or a DocumentFragment will be passed to it.
    fn adapt(self, node: &Node) -> Result<(), JsValue>;
}

/// No-op which allows to template empty ().
impl ParseNode for () {
    fn adapt(self, _node: &Node) -> Result<(), JsValue> {
        Ok(())
    }
}

macro_rules! impl_parse_node_node {
    ($t:ty) => {
        impl ParseNode for $t {
            fn adapt(self, node: &Node) -> Result<(), JsValue> {
                node.append_child(&self)?;
                Ok(())
            }
        }
    };
}

impl_parse_node_node!(Node);
impl_parse_node_node!(Element);
impl_parse_node_node!(DocumentFragment);
impl_parse_node_node!(JsHtmlConnect);

macro_rules! impl_parse_node_string {
    ($t:ty) => {
        impl ParseNode for $t {
            fn adapt(self, node: &Node) -> Result<(), JsValue> {
                let text = doc()?.create_text_node(&self);
                node.append_child(&text)?;
                Ok(())
            }
        }
    };
}

impl_parse_node_string!(&str);
impl_parse_node_string!(&String);
impl_parse_node_string!(String);

/// Upgrade concrete implementations with slices
impl<'a, T> ParseNode for &'a [T]
where
    &'a T: ParseNode,
{
    fn adapt(self, node: &Node) -> Result<(), JsValue> {
        for v in self {
            ParseNode::adapt(v, node)?;
        }
        Ok(())
    }
}

/// Upgrade concrete implementations with vectors
impl<T> ParseNode for Vec<T>
where
    T: ParseNode,
{
    fn adapt(self, node: &Node) -> Result<(), JsValue> {
        for v in self {
            ParseNode::adapt(v, node)?;
        }
        Ok(())
    }
}

/// Upgrade concrete implementations with options
impl<T> ParseNode for Option<T>
where
    T: ParseNode,
{
    fn adapt(self, node: &Node) -> Result<(), JsValue> {
        if let Some(v) = self {
            ParseNode::adapt(v, node)?;
        }
        Ok(())
    }
}

////////////////////////////// Promises

fn spawn_future_node<T>(future: Task<'static, T>) -> Result<DocumentFragment, JsValue>
where
    T: ParseNode + 'static,
{
    // Note: the trick here is to return a fragment holding an element (comment).
    // Replacing the element would work as far as comment has a parent.
    let doc = doc()?;
    let frag = doc.create_document_fragment();
    let comment = doc.create_comment("promise-resolver");
    frag.append_child(&comment)?;

    spawn_local(async move {
        let value = future.await;
        // template the result and add it
        let res = try_html!(value).and_then(|n| comment.replace_with_with_node_1(&n));
        if let Err(err) = res {
            console::error_1(&err);
            comment.remove();
        }
    });
    Ok(frag)
}

impl<T> ParseNode for Task<'static, T>
where
    T: ParseNode + 'static,
{
    fn adapt(self, node: &Node) -> Result<(), JsValue> {
        let elem_connect = spawn_future_node(self)?;
        node.append_child(&elem_connect)?;
        Ok(())
    }
}

//////////////////////////////////////////////////////////// Into Attributes

/// This is the version of ParseAttr with Ctx
pub trait ParseAttrCtx<T = ()> {
    /// This method is called during templating. Self is passed by value and so consumed in the process.
    fn adapt(self, node: &Element, attr: &str, ctx: &mut Ctx) -> Result<(), JsValue>;
}

impl<N> ParseAttrCtx for N
where
    N: ParseAttr,
{
    fn adapt(self, node: &Element, attr: &str, _ctx: &mut Ctx) -> Result<(), JsValue> {
        ParseAttr::adapt(self, node, attr)
    }
}

/// This trait is necessary for a struct to be passed as an attribute.
///
/// The provided generic is just a placeholder to distinguish two blanket implementations for FnMut(T) and FnMut().
pub trait ParseAttr {
    /// This method is called during templating. Self is passed by value and so consumed in the process.
    fn adapt(self, node: &Element, attr: &str) -> Result<(), JsValue>;
}

macro_rules! impl_into_attribute {
    ($t:ty) => {
        impl ParseAttr for $t {
            fn adapt(self, node: &Element, attr: &str) -> Result<(), JsValue> {
                node.set_attribute(attr, &self)
            }
        }
    };
}

impl_into_attribute!(&str);
impl_into_attribute!(&String);
impl_into_attribute!(String);

////////////////////////////// Callbacks

/// When the component disconnects we add a cleanup that removes the closure from the node.
/// The closure is owned and dropped and so cleanuped up, and there is not risk of calling via an event.
fn register_closure_cleanup(
    ctx: &Ctx,
    node: &Node,
    attr: &str,
    closure: ScopedClosure<'static, dyn FnMut(Event) + 'static>,
) {
    let node = WeakRef::new(node);
    let attr = attr.to_string();
    ctx.register_callback(move || {
        move || {
            let closure = closure.as_ref().unchecked_ref();
            if let Some(node) = node.deref() {
                let res = node.remove_event_listener_with_callback(&attr, closure);
                if let Err(e) = res {
                    console::error_1(&e);
                };
            }
        }
    });
}

struct EvenListenerInput<T>(T);

impl<F, T> ParseAttrCtx<EvenListenerInput<T>> for F
where
    F: FnMut(T) + 'static,
    T: JsCast,
{
    fn adapt(mut self, node: &Element, attr: &str, ctx: &mut Ctx) -> Result<(), JsValue> {
        let closure = Closure::own(move |event: Event| match event.dyn_into::<T>() {
            Ok(sub_event) => self(sub_event),
            Err(err) => console::error_2(
                &format!("Event does not match type {}", type_name::<T>()).into(),
                &err,
            ),
        });

        node.add_event_listener_with_callback(attr, closure.as_ref().unchecked_ref())?;

        register_closure_cleanup(ctx, node, attr, closure);
        Ok(())
    }
}

struct EvenListenerNoInput;

impl<F> ParseAttrCtx<EvenListenerNoInput> for F
where
    F: FnMut() + 'static,
{
    fn adapt(mut self, node: &Element, attr: &str, ctx: &mut Ctx) -> Result<(), JsValue> {
        let closure = Closure::own(move |_: Event| self());

        node.add_event_listener_with_callback(attr, closure.as_ref().unchecked_ref())?;

        register_closure_cleanup(ctx, node, attr, closure);
        Ok(())
    }
}

//////////////////////////////////////////////////////////// Into Attributes Expressions

/// This is the version of ParseAttrExpr with Ctx
pub trait ParseAttrExprCtx {
    /// This method is called during templating. Self is passed by value and so consumed in the process.
    fn adapt(self, node: &Element, ctx: &mut Ctx) -> Result<(), JsValue>;
}

impl<N> ParseAttrExprCtx for N
where
    N: ParseAttrExpr,
{
    fn adapt(self, node: &Element, _ctx: &mut Ctx) -> Result<(), JsValue> {
        ParseAttrExpr::adapt(self, node)
    }
}

/// This trait is necessary for a struct to be passed as an attribute.
///
/// The provided generic is just a placeholder to distinguish two blanket implementations for FnMut(T) and FnMut().
pub trait ParseAttrExpr {
    /// This method is called during templating. Self is passed by value and so consumed in the process.
    fn adapt(self, node: &Element) -> Result<(), JsValue>;
}

macro_rules! impl_into_attribute {
    ($t:ty) => {
        impl ParseAttrExpr for $t {
            fn adapt(self, node: &Element) -> Result<(), JsValue> {
                node.set_attribute(&self, "")
            }
        }
    };
}

impl_into_attribute!(&str);
impl_into_attribute!(&String);
impl_into_attribute!(String);

//////////////////////////////////////////////////////////// Template

/// Templating macro.
///
/// It supposed nodes with content and without and comments.
///
/// Within the declaration of a node, attribute values are passed by token.
///
/// # Example
/// ```
/// let class = "dark".to_string();
/// let node = html!(<p class = class>"some text"</p>);
/// ```
///
/// Within the content of a node, values are also passed by token.
///
/// # Example
/// ```
/// let node = html!("just some text");
/// let parent_node = html!(<div "my-attribute" = { let t = "something"; t }>node</div>);
/// ```
#[macro_export]
macro_rules! __html {
    ($($tt:tt)*) => {{
        $crate::__try_html!($($tt)*).expect("Could not create the node")
    }};
}

pub use __html as html;

/// Templating macro (try).
#[macro_export]
macro_rules! __try_html {
    ($ctx:ident => $($tt:tt)*) => {{
        use web_sys::wasm_bindgen::JsValue;
        use web_sys::DocumentFragment;

        (|| -> Result<DocumentFragment, JsValue> {
            let fragment = $crate::utils::doc()?.create_document_fragment();
            $crate::__H_nodes!(@$ctx, [fragment __f,], $($tt)*);
            Ok(fragment)
        })()
    }};
    ($($tt:tt)*) => {{
        use web_sys::wasm_bindgen::JsValue;
        use web_sys::DocumentFragment;

        (|| -> Result<DocumentFragment, JsValue> {
            let fragment = $crate::utils::doc()?.create_document_fragment();
            $crate::__H_nodes!([fragment __f,], $($tt)*);
            Ok(fragment)
        })()
    }};
}

pub use __try_html as try_html;

#[macro_export]
macro_rules! __H_nodes {
    // COMMENT
    (
        $(@$ctx:expr,)?
        [$n:ident $nt:tt, $($ns:ident $nst:tt, )*],
        <!-- $text:tt --> $($tt:tt)*
    ) => {{
        let text = $text; // evalute the expression
        let comment = $crate::utils::doc()?.create_comment(&text);
        $n.append_child(&comment)?;
        $crate::__H_nodes!($(@$ctx,)? [$n $nt, $($ns $nst,)*], $($tt)*);
    }};

    // END CONTAINER ELEMENT - pop the element
    (
        $(@$ctx:expr,)?
        [$n:ident $nt:tt, $($ns:ident $nst:tt, )*],
        </ $tag:tt > $($tt:tt)*
    ) => {{
        // match again the current tag - compile time blocker
        macro_rules! match_ident {
            ($nt) => {};
            ($tag) => {compile_error!("Identifiers do not match!");};
        }
        match_ident!($tag);
        $crate::__H_nodes!($(@$ctx,)? [$($ns $nst,)*], $($tt)*);
    }};

    // START ELEMENT
    (
        $(@$ctx:expr,)?
        [$n:ident $nt:tt, $($ns:ident $nst:tt, )*],
        < $tag:tt $($tt:tt)*
    ) => {{
        let node = $crate::utils::doc()?.create_element($crate::__to_str!($tag))?;
        $n.append_child(&node)?;
        $crate::__H_attributes!($(@$ctx,)? [node $tag, $n $nt, $($ns $nst,)*], $($tt)*);
    }};

    // CONTENT (passed by value)
    (
        $(@$ctx:expr,)?
        [$n:ident $nt:tt, $($ns:ident $nst:tt, )*],
        $b:tt $($tt:tt)*
    ) => {{
        macro_rules! parse_with_ctx {
            () => { $crate::templates::ParseNode::adapt($b, &$n)? };
            ($c:expr) => { $crate::templates::ParseNodeCtx::adapt($b, &$n, $c)? };
        }
        parse_with_ctx!($($ctx)?);
        $crate::__H_nodes!($(@$ctx,)? [$n $nt, $($ns $nst,)*], $($tt)*);
    }};

    // END MACRO
    ($(@$ctx:expr,)? [$n:ident __f, ], ) => {};
}

#[macro_export]
macro_rules! __H_attributes {
    // END VOID ELEMENT - pop the element
    (
        $(@$ctx:expr,)?
        [$n:ident $nt:tt, $($ns:ident $nst:tt, )*],
        /> $($tt:tt)*
    ) => {{
        $crate::__H_nodes!($(@$ctx,)? [$($ns $nst, )*], $($tt)*);
    }};

    // END CONTAINER ELEMENT - keep the element
    (
        $(@$ctx:expr,)?
        [$n:ident $nt:tt, $($ns:ident $nst:tt, )*],
        > $($tt:tt)*
    ) => {{
        $crate::__H_nodes!($(@$ctx,)? [$n $nt, $($ns $nst, )*], $($tt)*);
    }};

    // ATTRIBUTE (passed by value)
    (
        $(@$ctx:expr,)?
        [$n:ident $nt:tt, $($ns:ident $nst:tt, )*],
        $a:tt = $v:tt $($tt:tt)*
    ) => {{
        macro_rules! parse_with_ctx {
            () => { $crate::templates::ParseAttr::adapt($v, &$n, $crate::__to_str!($a))?; };
            ($c:expr) => { $crate::templates::ParseAttrCtx::adapt($v, &$n, $crate::__to_str!($a), $c)?; };
        }
        parse_with_ctx!($($ctx)?);
        $crate::__H_attributes!($(@$ctx,)? [$n $nt, $($ns $nst, )*], $($tt)*);
    }};

    // ATTRIBUTE EXPR (pass by value)
    (
        $(@$ctx:expr,)?
        [$n:ident $nt:tt, $($ns:ident $nst:tt, )*],
        $a:tt $($tt:tt)*
    ) => {{
        macro_rules! parse_with_ctx {
            () => { $crate::templates::ParseAttrExpr::adapt($a, &$n)?; };
            ($c:expr) => { $crate::templates::ParseAttrExprCtx::adapt($a, &$n, $c)?; };
        }
        parse_with_ctx!($($ctx)?);
        $crate::__H_attributes!($(@$ctx,)? [$n $nt, $($ns $nst, )*], $($tt)*);
    }};
}

//////////////////////////////////////////////////////////// Tests

#[cfg(test)]
mod tests {
    use std::{
        cell::{Cell, RefCell},
        ops::AddAssign,
        rc::Rc,
    };

    use futures::FutureExt;
    use wasm_bindgen::JsCast;
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};
    use web_sys::{Comment, Element, HtmlElement, HtmlFormElement};

    use crate::{
        templates::{Ctx, html},
        utils::{
            doc,
            tests::{ListChildren, generate_div, yield_ev},
        },
    };

    wasm_bindgen_test_configure!(run_in_browser);

    // HTML TEMPLATING

    #[wasm_bindgen_test]
    fn node() {
        let frag = html!(<p>"text"</p>);
        let first_child = frag.first_child().unwrap();
        let text = first_child.text_content();
        assert_eq!(text.as_deref(), Some("text"));
    }

    #[wasm_bindgen_test]
    fn nest_node() {
        let frag = html!(<div><p>"text"</p></div>);
        let p = frag.query_selector("p").unwrap().unwrap();
        let text = p.text_content();
        assert_eq!(text.as_deref(), Some("text"));
    }

    #[wasm_bindgen_test]
    fn list_nodes() {
        let frag = html!(<div>"node1"</div><p>"node2"</p>);
        let children = frag.list_children();
        let tags: Vec<_> = children
            .into_iter()
            .map(|n| n.dyn_ref::<Element>().map(|t| t.tag_name()))
            .collect();
        assert_eq!(tags, [Some("DIV".into()), Some("P".into())]);
    }

    // COMMENTS

    #[wasm_bindgen_test]
    fn comment() {
        let frag = html!(<!-- "and so?" -->);
        let child: Result<Comment, _> = frag.first_child().unwrap().dyn_into();
        assert!(matches!(child, Ok(_)));
        assert_eq!(child.unwrap().text_content().as_deref(), Some("and so?"))
    }

    #[wasm_bindgen_test]
    fn comment_string() {
        let frag = html!(<!-- {format!("String {}", 1)} -->);
        let child: Result<Comment, _> = frag.first_child().unwrap().dyn_into();
        assert!(matches!(child, Ok(_)));
        assert_eq!(child.unwrap().text_content().as_deref(), Some("String 1"))
    }

    // PASSING NODES

    #[wasm_bindgen_test]
    fn add_node_solo() {
        let node = doc().unwrap().create_element("div").unwrap();
        let frag = html!({ node.clone() });
        let children: Vec<_> = frag
            .list_children()
            .into_iter()
            .map(|e| e.dyn_into::<Element>())
            .collect();
        assert_eq!(children, [Ok(node)]);
    }

    #[wasm_bindgen_test]
    fn add_node_flat() {
        let node = doc().unwrap().create_element("div").unwrap();
        let frag = html!({ node.clone() }<p>{"text".to_string()}</p>);
        let first_child = frag.first_child().unwrap().dyn_into::<Element>();
        assert_eq!(first_child, Ok(node));
    }

    #[wasm_bindgen_test]
    fn add_node_nested() {
        let node = doc().unwrap().create_element("p").unwrap();
        let frag = html!(<div>{ node.clone() }</div>);
        let child = frag.first_child().unwrap();
        let child_child = child.first_child().unwrap().dyn_into::<Element>();
        assert_eq!(child_child, Ok(node));
    }

    // PASSING CSS

    #[wasm_bindgen_test]
    fn css_single() {
        let frag = html!(<div style="display: none; visibility: hidden;"></div>);
        let child: HtmlElement = frag.first_child().unwrap().dyn_into().unwrap();
        let style = child.style();
        assert_eq!(style.get_property_value("display").as_deref(), Ok("none"));
        assert_eq!(
            style.get_property_value("visibility").as_deref(),
            Ok("hidden")
        );
    }

    #[wasm_bindgen_test]
    fn css_empty() {
        let frag = html!(<div style=""></div>);
        let child: HtmlElement = frag.first_child().unwrap().dyn_into().unwrap();
        let style = child.style();
        assert_eq!(style.length(), 0);
    }

    // PASSING ATTRIBUTES

    #[wasm_bindgen_test]
    fn attribute_single() {
        let num = "55";
        let frag = html!(<"div-1" class=num></"div-1">);
        let child: HtmlElement = frag.first_child().unwrap().dyn_into().unwrap();
        assert_eq!(child.class_name(), "55");
    }

    #[wasm_bindgen_test]
    fn attribute_empty() {
        let frag = html!(<abc rest={""}/>);
        let child: HtmlElement = frag.first_child().unwrap().dyn_into().unwrap();
        assert_eq!(child.get_attribute("rest").as_deref(), Some(""));
    }

    #[wasm_bindgen_test]
    fn attribute_flag() {
        let frag = html!(<"well" "ok-nice"="" />);
        let child: HtmlElement = frag.first_child().unwrap().dyn_into().unwrap();
        assert_eq!(child.get_attribute("ok-nice").as_deref(), Some(""));
    }

    #[wasm_bindgen_test]
    fn attribute_space() {
        let frag = html!(<div custom = (&"works".to_string())></div>);
        let child: HtmlElement = frag.first_child().unwrap().dyn_into().unwrap();
        assert_eq!(child.get_attribute("custom").as_deref(), Some("works"));
    }

    // ATTRIBUTE EXPRESSION

    #[wasm_bindgen_test]
    fn attribute_str() {
        let frag = html!(<div "custom" {"test"}></div>);
        let child: HtmlElement = frag.first_child().unwrap().dyn_into().unwrap();
        assert_eq!(child.get_attribute("custom").as_deref(), Some(""));
        assert_eq!(child.get_attribute("test").as_deref(), Some(""));
    }

    // PASSING EVENTS / CALLBACKS

    #[wasm_bindgen_test]
    fn event_single() {
        let is_clicked = Rc::new(Cell::new(false));
        let is_clicked_clone = is_clicked.clone();
        let ctx = &mut Ctx::new();
        let frag = html!(ctx => <div click={move |_: web_sys::PointerEvent| {
            is_clicked_clone.set(true);
        } }></div>);
        let child: HtmlElement = frag.first_child().unwrap().dyn_into().unwrap();
        child.click();
        assert!(is_clicked.get());
    }

    #[wasm_bindgen_test]
    fn event_multi() {
        let ev = Rc::new(RefCell::new(0));
        let ev_click = ev.clone();
        let ev_focus = ev.clone();
        let callback = move || ev_click.borrow_mut().add_assign(1 as i32);
        let ctx = &mut Ctx::new();
        let frag = html!(ctx => <form
            click={callback}
            reset={move || ev_focus.borrow_mut().add_assign(1_i32)}
        />);

        let node: HtmlFormElement = frag.first_child().unwrap().dyn_into().unwrap();
        node.click();
        node.reset();

        assert_eq!(*ev.borrow(), 2);
    }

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
        let res = async {
            let v: Option<String> = None;
            v
        }
        .boxed_local();
        let frag = html!(res);
        let div = generate_div();
        div.append_with_node_1(&frag).unwrap();

        yield_ev(1).await;

        assert_eq!(div.list_children().len(), 0);
    }
}

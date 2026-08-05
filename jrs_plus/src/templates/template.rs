use wasm_bindgen::JsValue;
use web_sys::{DocumentFragment, Element, Node};

use crate::{templates::Ctx, utils::doc};

//////////////////////////////////////////////////////////// Into Nodes

/// This trait is necessary for passing structs to the macro templating "H".
///
/// In order to be templatable, define this for generics Element and DocumentFragment.
pub trait ParseNode {
    /// This method is called during templating and either an Element or a DocumentFragment will be passed to it.
    fn adapt(self, node: &Node, ctx: &mut Ctx) -> Result<(), JsValue>;
}

/// No-op which allows to template empty ().
impl ParseNode for () {
    fn adapt(self, _node: &Node, _ctx: &mut Ctx) -> Result<(), JsValue> {
        Ok(())
    }
}

macro_rules! impl_parse_node_node {
    ($t:ty) => {
        impl ParseNode for $t {
            fn adapt(self, node: &Node, _ctx: &mut Ctx) -> Result<(), JsValue> {
                node.append_child(&self)?;
                Ok(())
            }
        }
    };
}

impl_parse_node_node!(Node);
impl_parse_node_node!(&Node);
impl_parse_node_node!(Element);
impl_parse_node_node!(&Element);
impl_parse_node_node!(DocumentFragment);
impl_parse_node_node!(&DocumentFragment);

macro_rules! impl_parse_node_string {
    ($t:ty) => {
        impl ParseNode for $t {
            fn adapt(self, node: &Node, _ctx: &mut Ctx) -> Result<(), JsValue> {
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

/// Implementation for iterators
fn iter_adapt<T>(
    iter: impl IntoIterator<Item = T>,
    node: &Node,
    ctx: &mut Ctx,
) -> Result<(), JsValue>
where
    T: ParseNode,
{
    for v in iter {
        ParseNode::adapt(v, node, ctx)?;
    }
    Ok(())
}

/// Upgrade concrete implementations with slices
impl<'a, T> ParseNode for &'a [T]
where
    &'a T: ParseNode,
{
    fn adapt(self, node: &Node, ctx: &mut Ctx) -> Result<(), JsValue> {
        iter_adapt(self, node, ctx)
    }
}

impl<T, const N: usize> ParseNode for [T; N]
where
    T: ParseNode,
{
    fn adapt(self, node: &Node, ctx: &mut Ctx) -> Result<(), JsValue> {
        iter_adapt(self, node, ctx)
    }
}

/// Upgrade concrete implementations with vectors
impl<T> ParseNode for Vec<T>
where
    T: ParseNode,
{
    fn adapt(self, node: &Node, ctx: &mut Ctx) -> Result<(), JsValue> {
        iter_adapt(self, node, ctx)
    }
}

/// Upgrade concrete implementations with options
impl<T> ParseNode for Option<T>
where
    T: ParseNode,
{
    fn adapt(self, node: &Node, ctx: &mut Ctx) -> Result<(), JsValue> {
        if let Some(v) = self {
            ParseNode::adapt(v, node, ctx)?;
        }
        Ok(())
    }
}

//////////////////////////////////////////////////////////// Into Attributes

/// This trait is necessary for a struct to be passed as an attribute.
///
/// The provided generic is just a placeholder to distinguish two blanket implementations for FnMut(T) and FnMut().
pub trait ParseAttr<T> {
    /// This method is called during templating. Self is passed by value and so consumed in the process.
    fn adapt(self, node: &Element, attr: &str, ctx: &mut Ctx) -> Result<(), JsValue>;
}

macro_rules! impl_into_attribute {
    ($t:ty) => {
        impl ParseAttr<$t> for $t {
            fn adapt(self, node: &Element, attr: &str, _ctx: &mut Ctx) -> Result<(), JsValue> {
                node.set_attribute(attr, &self)
            }
        }
    };
}

impl_into_attribute!(&str);
impl_into_attribute!(&String);
impl_into_attribute!(String);

//////////////////////////////////////////////////////////// Into Attributes Expressions

/// This trait is necessary for a struct to be passed as an attribute.
///
/// The provided generic is just a placeholder to distinguish two blanket implementations for FnMut(T) and FnMut().
pub trait ParseAttrExpr<T> {
    /// This method is called during templating. Self is passed by value and so consumed in the process.
    fn adapt(self, node: &Element, ctx: &mut Ctx) -> Result<(), JsValue>;
}

macro_rules! impl_into_attribute {
    ($t:ty) => {
        impl ParseAttrExpr<$t> for $t {
            fn adapt(self, node: &Element, _ctx: &mut Ctx) -> Result<(), JsValue> {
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
#[doc(hidden)]
#[macro_export]
macro_rules! __html {
    ($($tt:tt)*) => {{
        $crate::__try_html!($($tt)*).expect("Could not create the node")
    }};
}

pub use __html as html;

/// Templating macro (try).
#[doc(hidden)]
#[macro_export]
macro_rules! __try_html {
    ($($tt:tt)*) => {{
        use ::web_sys::wasm_bindgen::JsValue;
        use ::web_sys::DocumentFragment;

        (|| -> Result<DocumentFragment, JsValue> {
            let doc = $crate::utils::doc()?;
            let fragment = doc.create_document_fragment();
            #[allow(unused_mut)]
            let mut ctx = $crate::templates::Ctx::new();
            $crate::__H_nodes!(doc, [fragment ctx __f,], $($tt)*);
            ctx.attach_to_parent(&fragment)?;
            Ok(fragment)
        })()
    }};
}

pub use __try_html as try_html;

#[macro_export]
macro_rules! __H_nodes {
    // COMMENT
    (
        $doc:ident,
        [$n:ident $ctx:ident $nt:tt, $($ns:ident $ctxs:ident $nst:tt, )*],
        <!-- $text:tt --> $($tt:tt)*
    ) => {{
        let text = $text; // evalute the expression
        let comment = $doc.create_comment(&text);
        $n.append_child(&comment)?;
        $crate::__H_nodes!($doc, [$n $ctx $nt, $($ns $ctxs $nst,)*], $($tt)*);
    }};

    // END CONTAINER ELEMENT - pop the element
    (
        $doc:ident,
        [$n:ident $ctx:ident $nt:tt, $($ns:ident $ctxs:ident $nst:tt, )*],
        </ $tag:tt > $($tt:tt)*
    ) => {{
        // match again the current tag - compile time blocker
        macro_rules! match_ident {
            ($nt) => {};
            ($tag) => {compile_error!("Identifiers do not match!");};
        }
        match_ident!($tag);
        $ctx.attach_to_parent(&$n)?;
        $crate::__H_nodes!($doc, [$($ns $ctxs $nst,)*], $($tt)*);
    }};

    // START ELEMENT
    (
        $doc:ident,
        [$n:ident $ctx:ident $nt:tt, $($ns:ident $ctxs:ident $nst:tt, )*],
        < $tag:tt $($tt:tt)*
    ) => {{
        let node = $doc.create_element($crate::__to_str!($tag))?;
        $n.append_child(&node)?;
        #[allow(unused_mut)]
        let mut ctx = $crate::templates::Ctx::new();
        $crate::__H_attributes!($doc, [node ctx $tag, $n $ctx $nt, $($ns $ctxs $nst,)*], $($tt)*);
    }};

    // CONTENT (passed by value)
    (
        $doc:ident,
        [$n:ident $ctx:ident $nt:tt, $($ns:ident $ctxs:ident $nst:tt, )*],
        $b:tt $($tt:tt)*
    ) => {{
        $crate::templates::ParseNode::adapt($b, &$n, &mut $ctx)?;
        $crate::__H_nodes!($doc, [$n $ctx $nt, $($ns $ctxs $nst,)*], $($tt)*);
    }};

    // END MACRO
    (
        $doc:ident,
        [$n:ident $ctx:ident __f, ],
    ) => {};
}

#[macro_export]
macro_rules! __H_attributes {
    // END VOID ELEMENT - pop the element
    (
        $doc:ident,
        [$n:ident $ctx:ident $nt:tt, $($ns:ident $ctxs:ident $nst:tt, )*],
        /> $($tt:tt)*
    ) => {{
        $ctx.attach_to_parent(&$n)?;
        $crate::__H_nodes!($doc, [$($ns $ctxs $nst, )*], $($tt)*);
    }};

    // END CONTAINER ELEMENT - keep the element
    (
        $doc:ident,
        [$n:ident $ctx:ident $nt:tt, $($ns:ident $ctxs:ident $nst:tt, )*],
        > $($tt:tt)*
    ) => {{
        $crate::__H_nodes!($doc, [$n $ctx $nt, $($ns $ctxs $nst, )*], $($tt)*);
    }};

    // ATTRIBUTE (passed by value)
    (
        $doc:ident,
        [$n:ident $ctx:ident $nt:tt, $($ns:ident $ctxs:ident $nst:tt, )*],
        $a:tt = $v:tt $($tt:tt)*
    ) => {{
        $crate::templates::ParseAttr::adapt($v, &$n, $crate::__to_str!($a), &mut $ctx)?;
        $crate::__H_attributes!($doc, [$n $ctx $nt, $($ns $ctxs $nst, )*], $($tt)*);
    }};

    // ATTRIBUTE EXPR (pass by value)
    (
        $doc:ident,
        [$n:ident $ctx:ident $nt:tt, $($ns:ident $ctxs:ident $nst:tt, )*],
        $a:tt $($tt:tt)*
    ) => {{
        $crate::templates::ParseAttrExpr::adapt($a, &$n, &mut $ctx)?;
        $crate::__H_attributes!($doc, [$n $ctx $nt, $($ns $ctxs $nst, )*], $($tt)*);
    }};
}

//////////////////////////////////////////////////////////// Tests

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use wasm_bindgen::JsCast;
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};
    use web_sys::{Comment, Element, HtmlElement};

    use crate::{
        templates::html,
        utils::{doc, tests::ListChildren},
    };

    wasm_bindgen_test_configure!(run_in_browser);

    // Html Templating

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

    // Comments

    #[wasm_bindgen_test]
    fn comment() {
        let frag = html!(<!-- "and so?" -->);
        let child: Result<Comment, _> = frag.first_child().unwrap().dyn_into();
        assert_matches!(child, Ok(_));
        assert_eq!(child.unwrap().text_content().as_deref(), Some("and so?"))
    }

    #[wasm_bindgen_test]
    fn comment_string() {
        let frag = html!(<!-- {format!("String {}", 1)} -->);
        let child: Result<Comment, _> = frag.first_child().unwrap().dyn_into();
        assert_matches!(child, Ok(_));
        assert_eq!(child.unwrap().text_content().as_deref(), Some("String 1"))
    }

    // Nodes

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

    // Css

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

    // Attributes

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

    // Attribute expressions

    #[wasm_bindgen_test]
    fn attribute_str() {
        let frag = html!(<div "custom" {"test"}></div>);
        let child: HtmlElement = frag.first_child().unwrap().dyn_into().unwrap();
        assert_eq!(child.get_attribute("custom").as_deref(), Some(""));
        assert_eq!(child.get_attribute("test").as_deref(), Some(""));
    }
}

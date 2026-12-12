use wasm_bindgen::JsValue;
use web_sys::{DocumentFragment, Element, Node};

use crate::{templates::Ctx, utils::doc};

//////////////////////////////////////////////////////////// Into Nodes

/// This trait is necessary for passing structs to the macro templating "H".
///
/// In order to be templatable, define this for generics Element and DocumentFragment.
#[doc(hidden)]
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
fn iter_adapt_node<T>(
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

macro_rules! impl_parse_node_iterator {
    ($($tt:tt)*) => {
        $($tt)* {
            fn adapt(self, node: &Node, ctx: &mut Ctx) -> Result<(), JsValue> {
                iter_adapt_node(self, node, ctx)
            }
        }
    };
}

impl_parse_node_iterator! { impl<'a, T> ParseNode for &'a [T] where &'a T: ParseNode }
impl_parse_node_iterator! { impl<T, const N: usize> ParseNode for [T; N] where T: ParseNode }
impl_parse_node_iterator! { impl<T> ParseNode for Vec<T> where T: ParseNode }
impl_parse_node_iterator! { impl<T> ParseNode for Option<T> where T: ParseNode }

//////////////////////////////////////////////////////////// Into Attributes

/// This trait is necessary for a struct to be passed as an attribute.
///
/// The provided generic is just a placeholder to distinguish two blanket implementations for FnMut(T) and FnMut().
#[doc(hidden)]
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
#[doc(hidden)]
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

/// Implementation for iterators
fn iter_adapt_attr_expr<T>(
    iter: impl IntoIterator<Item = T>,
    node: &Element,
    ctx: &mut Ctx,
) -> Result<(), JsValue>
where
    T: ParseAttrExpr<T>,
{
    for v in iter {
        ParseAttrExpr::adapt(v, node, ctx)?;
    }
    Ok(())
}

macro_rules! impl_parse_attr_expr_iterator {
    ($($tt:tt)*) => {
        $($tt)* {
            fn adapt(self, node: &Element, ctx: &mut Ctx) -> Result<(), JsValue> {
                iter_adapt_attr_expr(self, node, ctx)
            }
        }
    };
}

impl_parse_attr_expr_iterator! { impl<'a, T> ParseAttrExpr<&'a [T]> for &'a [T] where &'a T: ParseAttrExpr<&'a T> }
impl_parse_attr_expr_iterator! { impl<T, const N: usize> ParseAttrExpr<[T; N]> for [T; N] where T: ParseAttrExpr<T> }
impl_parse_attr_expr_iterator! { impl<T> ParseAttrExpr<Vec<T>> for Vec<T> where T: ParseAttrExpr<T> }
impl_parse_attr_expr_iterator! { impl<T> ParseAttrExpr<Option<T>> for Option<T> where T: ParseAttrExpr<T> }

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
        let frag = html!({ node.clone() }<p>{ "text".to_string() }</p>);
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
        let frag = html!(<"div-1" class={ num }></"div-1">);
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
        let frag = html!(<"well" "ok-nice" = "" />);
        let child: HtmlElement = frag.first_child().unwrap().dyn_into().unwrap();
        assert_eq!(child.get_attribute("ok-nice").as_deref(), Some(""));
    }

    #[wasm_bindgen_test]
    fn attribute_space() {
        let frag = html!(<div custom = { &"works".to_string() }></div>);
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

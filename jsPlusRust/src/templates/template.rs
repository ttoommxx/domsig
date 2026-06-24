use std::{any::type_name, borrow::Cow};

use wasm_bindgen::{
    JsCast, JsValue,
    prelude::{Closure, ScopedClosure, wasm_bindgen},
};
use web_sys::{DocumentFragment, Element, Node};
use web_sys::{console, js_sys::Array};

//////////////////////////////////////////////////////////// INTO NODES

/// This trait is necessary for passing structs to the macro templating "H".
///
/// In order to be templatable, define this for generics Element and DocumentFragment.
pub trait ParseNode<T> {
    /// This method is called during templating and either an Element or a DocumentFragment will be passed to it.
    fn adapt(&self, node: &T) -> Result<(), JsValue>;
}

macro_rules! impl_parse_node_methods {
    ($node:ty, @array) => {
        impl ParseNode<$node> for Array {
            fn adapt(&self, node: &$node) -> Result<(), JsValue> {
                node.append_with_node(self)
            }
        }
    };

    ($node:ty, @node $t:ty $(, @gen $($tt:tt)* )?) => {
        impl$(< $($tt)* >)? ParseNode<$node> for $t {
            fn adapt(&self, node: &$node) -> Result<(), JsValue> {
                node.append_with_node_1(self)
            }
        }

        impl$(< $($tt)* >)? ParseNode<$node> for &[$t] {
            fn adapt(&self, node: &$node) -> Result<(), JsValue> {
                for t in self.iter() {
                    node.append_with_node_1(t)?;
                }
                Ok(())
            }
        }

        impl$(< $($tt)* >)? ParseNode<$node> for Vec<$t> {
            fn adapt(&self, node: &$node) -> Result<(), JsValue> {
                for t in self.iter() {
                    node.append_with_node_1(t)?;
                }
                Ok(())
            }
        }
    };

    ($node:ty, @str $t:ty $(, @gen $($tt:tt)* )?) => {
        impl$(< $($tt)* >)? ParseNode<$node> for $t {
            fn adapt(&self, node: &$node) -> Result<(), JsValue> {
                node.append_with_str_1(self)
            }
        }

        impl$(< $($tt)* >)? ParseNode<$node> for &[$t] {
            fn adapt(&self, node: &$node) -> Result<(), JsValue> {
                for t in self.iter() {
                    node.append_with_str_1(t)?;
                }
                Ok(())
            }
        }

        impl$(< $($tt)* >)? ParseNode<$node> for Vec<$t> {
            fn adapt(&self, node: &$node) -> Result<(), JsValue> {
                for t in self.iter() {
                    node.append_with_str_1(t)?;
                }
                Ok(())
            }
        }
    };
}

macro_rules! impl_parse_node {
    ($node:ty) => {
        impl_parse_node_methods!($node, @array);
        impl_parse_node_methods!($node, @node Node);
        impl_parse_node_methods!($node, @node Element);
        impl_parse_node_methods!($node, @node DocumentFragment);
        impl_parse_node_methods!($node, @str String);
        impl_parse_node_methods!($node, @str &str);
        impl_parse_node_methods!($node, @str Cow<'a, str>, @gen 'a);
    };
}

impl_parse_node!(Element);
impl_parse_node!(DocumentFragment);

//////////////////////////////////////////////////////////// INTO ATTRIBUTES

/// This trait is necessary for a struct to be passed as an attribute.
///
/// The provided generic is just a placeholder to distinguish two blanket implementations for FnMut(T) and FnMut().
pub trait ParseAttr<T = ()> {
    /// This method is called during templating. Self is passed by value and so consumed in the process.
    fn adapt(self, node: &Element, attr: &str) -> Result<(), JsValue>;
}

macro_rules! impl_into_attribute {
    (@str $t:ty $(, @gen $($tt:tt)* )?) => {
        impl$(< $($tt)* >)? ParseAttr for $t {
            fn adapt(self, node: &Element, attr: &str) -> Result<(), JsValue> {
                node.set_attribute(attr, self)
            }
        }
    };

    (@str-owned $t:ty $(, @gen $($tt:tt)* )?) => {
        impl$(< $($tt)* >)? ParseAttr for $t {
            fn adapt(self, node: &Element, attr: &str) -> Result<(), JsValue> {
                node.set_attribute(attr, &self)
            }
        }
    };
}

impl_into_attribute!(@str &str);
impl_into_attribute!(@str &String);
impl_into_attribute!(@str &Cow<'a, str>, @gen 'a);
impl_into_attribute!(@str-owned String);
impl_into_attribute!(@str-owned Cow<'a, str>, @gen 'a);

/////////////// CALLBACKS

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = Element)]
    pub type JsElement;

    #[wasm_bindgen(method, js_name = addEventListener)]
    fn register_event(
        this: &JsElement,
        attr: &str,
        callback: ScopedClosure<'static, dyn FnMut(web_sys::Event)>,
    );
}

impl<F: FnMut(T) + 'static, T: JsCast> ParseAttr<(T,)> for F {
    fn adapt(mut self, node: &Element, attr: &str) -> Result<(), JsValue> {
        let closure = Closure::own(move |event: web_sys::Event| {
            if let Ok(sub_event) = event.dyn_into::<T>() {
                self(sub_event);
            } else {
                console::error_1(
                    &format!("Current event does not match the type {}", type_name::<T>()).into(),
                );
            }
        });
        let node: JsElement = node.clone().dyn_into()?;
        node.register_event(attr, closure);
        Ok(())
    }
}

impl<F: FnMut() + 'static> ParseAttr for F {
    fn adapt(mut self, node: &Element, attr: &str) -> Result<(), JsValue> {
        let closure = Closure::own(move |_: web_sys::Event| self());
        let node: JsElement = node.clone().dyn_into()?;
        node.register_event(attr, closure);
        Ok(())
    }
}

//////////////////////////////////////////////////////////// INTO ATTRIBUTES EXPRESSION

/// This trait is necessary for a struct to be passed as an attribute.
///
/// The provided generic is just a placeholder to distinguish two blanket implementations for FnMut(T) and FnMut().
pub trait ParseAttrExpr {
    /// This method is called during templating. Self is passed by value and so consumed in the process.
    fn adapt(&self, node: &Element) -> Result<(), JsValue>;
}

macro_rules! impl_into_attribute {
    (@str $t:ty $(, @gen $($tt:tt)* )?) => {
        impl$(< $($tt)* >)? ParseAttrExpr for $t {
            fn adapt(&self, node: &Element) -> Result<(), JsValue> {
                node.set_attribute(self, "")
            }
        }
    };
}

impl_into_attribute!(@str &str);
impl_into_attribute!(@str String);
impl_into_attribute!(@str Cow<'a, str>, @gen 'a);
impl_into_attribute!(@str str);

//////////////////////////////////////////////////////////// TEMPLATE

/// Templating declarative macro.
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
        use web_sys::wasm_bindgen::JsValue;
        use web_sys::DocumentFragment;

        (|| -> Result<DocumentFragment, JsValue> {
            let fragment = $crate::utils::doc().create_document_fragment();
            $crate::__H_nodes!([fragment __f,], $($tt)*);
            Ok(fragment)
        })().expect("Could not create the node")
    }};
}

pub use __html as html;

#[macro_export]
macro_rules! __H_nodes {
    // COMMENT
    (
        [$n:ident $nt:tt, $($ns:ident $nst:tt, )*],
        <!-- $text:tt --> $($tt:tt)*
    ) => {{
        let text = $text; // evalute the expression
        let comment = $crate::utils::doc().create_comment(&text);
        $n.append_child(&comment)?;
        $crate::__H_nodes!([$n $nt, $($ns $nst,)*], $($tt)*);
    }};

    // END CONTAINER ELEMENT - pop the element
    (
        [$n:ident $nt:tt, $($ns:ident $nst:tt, )*],
        </ $tag:tt > $($tt:tt)*
    ) => {{
        // match again the current tag - compile time blocker
        macro_rules! match_ident {
            ($nt) => {};
            ($tag) => {compile_error!("Identifiers do not match!");};
        }
        match_ident!($tag);
        $crate::__H_nodes!([$($ns $nst,)*], $($tt)*);
    }};

    // START ELEMENT
    (
        [$n:ident $nt:tt, $($ns:ident $nst:tt, )*],
        < $tag:tt $($tt:tt)*
    ) => {{
        let node = $crate::utils::doc().create_element($crate::__to_str!($tag))?;
        $n.append_child(&node)?;
        $crate::__H_attributes!([node $tag, $n $nt, $($ns $nst,)*], $($tt)*);
    }};

    // CONTENT (passed by reference)
    (
        [$n:ident $nt:tt, $($ns:ident $nst:tt, )*],
        $b:tt $($tt:tt)*
    ) => {{
        $crate::templates::ParseNode::adapt(&$b, &$n)?;
        $crate::__H_nodes!([$n $nt, $($ns $nst,)*], $($tt)*);
    }};

    // END MACRO
    ([$n:ident __f, ], ) => {};
}

#[macro_export]
macro_rules! __H_attributes {
    // END VOID ELEMENT - pop the element
    (
        [$n:ident $nt:tt, $($ns:ident $nst:tt, )*],
        /> $($tt:tt)*
    ) => {{
        $crate::__H_nodes!([$($ns $nst, )*], $($tt)*);
    }};

    // END CONTAINER ELEMENT - keep the element
    (
        [$n:ident $nt:tt, $($ns:ident $nst:tt, )*],
        > $($tt:tt)*
    ) => {{
        $crate::__H_nodes!([$n $nt, $($ns $nst, )*], $($tt)*);
    }};

    // ATTRIBUTE (passed by value)
    (
        [$n:ident $nt:tt, $($ns:ident $nst:tt, )*],
        $a:tt = $v:tt $($tt:tt)*
    ) => {{
        $crate::templates::ParseAttr::adapt($v, &$n, $crate::__to_str!($a))?;
        $crate::__H_attributes!([$n $nt, $($ns $nst, )*], $($tt)*);
    }};

    // ATTRIBUTE EXPR (pass by reference)
    (
        [$n:ident $nt:tt, $($ns:ident $nst:tt, )*],
        $a:tt $($tt:tt)*
    ) => {{
        $crate::templates::ParseAttrExpr::adapt(&$a, &$n)?;
        $crate::__H_attributes!([$n $nt, $($ns $nst, )*], $($tt)*);
    }};
}

//////////////////////////////////////////////////////////// Tests

#[cfg(test)]
mod tests {
    use std::{
        cell::{Cell, RefCell},
        rc::Rc,
    };

    use wasm_bindgen::JsCast;
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};
    use web_sys::{Comment, Element, HtmlElement, HtmlFormElement, Node};

    use crate::{templates::html, utils::doc};

    trait ListChildren {
        fn list_children(&self) -> Vec<Node>;
    }

    impl ListChildren for Node {
        fn list_children(&self) -> Vec<Node> {
            let children = self.child_nodes();
            let mut res = Vec::with_capacity(children.length() as usize);
            for i in 0..children.length() {
                if let Some(n) = children.get(i) {
                    res.push(n);
                }
            }
            res
        }
    }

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
        let node = doc().create_element("div").unwrap();
        let frag = html!(node);
        let children: Vec<_> = frag
            .list_children()
            .into_iter()
            .map(|e| e.dyn_into::<Element>())
            .collect();
        assert_eq!(children, [Ok(node)]);
    }

    #[wasm_bindgen_test]
    fn add_node_flat() {
        let node = doc().create_element("div").unwrap();
        let frag = html!(node<p>"text"</p>);
        let first_child = frag.first_child().unwrap().dyn_into::<Element>();
        assert_eq!(first_child, Ok(node));
    }

    #[wasm_bindgen_test]
    fn add_node_nested() {
        let node = doc().create_element("p").unwrap();
        let frag = html!(<div>node</div>);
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
        let frag = html!(<div custom = ("works".to_string())></div>);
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
        let frag = html!(<div click={move |_: web_sys::PointerEvent| {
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
        let callback = move || *ev_click.borrow_mut() += 1;
        let frag = html!(<form
            click={callback}
            reset={move || {*ev_focus.borrow_mut() += 1}}
        />);

        let node: HtmlFormElement = frag.first_child().unwrap().dyn_into().unwrap();
        node.click();
        node.reset();

        assert_eq!(*ev.borrow(), 2);
    }

    // PASSING PROMISES

    // TODO: from here
}

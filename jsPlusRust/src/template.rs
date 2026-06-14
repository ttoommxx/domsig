use std::borrow::Cow;
use std::cell::Cell;

use web_sys::js_sys::Reflect;
use web_sys::wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::{Document, DocumentFragment, Element, Event, Node, window};

//////////////////////////////////////////////////////////// UTILS

pub(crate) fn document() -> Document {
    window()
        .expect("No window found")
        .document()
        .expect("No document found")
}

pub(crate) fn get_callback_id() -> String {
    thread_local! {
        static ID: Cell<u64> = Cell::new(0);
    }
    ID.with(|c| {
        let id = c.get();
        c.set(id + 1);
        format!("_callback_{}", id)
    })
}

//////////////////////////////////////////////////////////// INTO NODES

pub trait IntoNode {
    fn write(&self, node: &Element) -> Result<(), JsValue>;
}

macro_rules! _impl_into_node {
    (@node $t:ty $(, @lifetimes $($tt:tt)* )?) => {
        impl$(< $($tt)* >)? IntoNode for $t {
            fn write(&self, node: &Element) -> Result<(), JsValue> {
                node.append_with_node_1(self)
            }
        }

        impl$(< $($tt)* >)? IntoNode for &[$t] {
            fn write(&self, node: &Element) -> Result<(), JsValue> {
                for t in self.iter() {
                    node.append_with_node_1(t)?;
                }
                Ok(())
            }
        }
    };
    (@str $t:ty $(, @lifetimes $($tt:tt)* )?) => {
        impl$(< $($tt)* >)? IntoNode for $t {
            fn write(&self, node: &Element) -> Result<(), JsValue> {
                node.append_with_str_1(self)
            }
        }

        impl$(< $($tt)* >)? IntoNode for &[$t] {
            fn write(&self, node: &Element) -> Result<(), JsValue> {
                for t in self.iter() {
                    node.append_with_str_1(t)?;
                }
                Ok(())
            }
        }
    };
}

_impl_into_node!(@node Node);
_impl_into_node!(@node Element);
_impl_into_node!(@node DocumentFragment);
_impl_into_node!(@str String);
_impl_into_node!(@str &str);
_impl_into_node!(@str Cow<'a, str>, @lifetimes 'a);

//////////////////////////////////////////////////////////// INTO ATTRIBUTES

pub trait IntoAttribute {
    fn write(&self, node: &Element, attr: &str) -> Result<(), JsValue>;
}

macro_rules! _impl_into_attribute {
    (@str $t:ty $(, @lifetimes $($tt:tt)* )?) => {
        impl$(< $($tt)* >)? IntoAttribute for $t {
            fn write(&self, node: &Element, attr: &str) -> Result<(), JsValue> {
                node.set_attribute(attr, &self)
            }
        }
    }
}

_impl_into_attribute!(@str String);
_impl_into_attribute!(@str &str);
_impl_into_attribute!(@str Cow<'a, str>, @lifetimes 'a);

//////////////////////////////////////////////////////////// TEMPLATE

macro_rules! H {
    ($($tt:tt)*) => {{
        let fragment = document().create_document_fragment();
        _H!([fragment _f,], $($tt)*);
        fragment
    }};
}

macro_rules! _H {
    // COMMENT
    (
        [$n:ident $nt:ident, $($ns:ident $nst:ident, )*],
        <!-- $text:literal --> $($tt:tt)*
    ) => {{
        let comment = document().create_comment($text);
        $n.append_child(&comment)?;
        _H!([$n $nt, $($ns $nst,)*], $($tt)*);
    }};

    // START ELEMENT
    (
        [$n:ident $nt:ident, $($ns:ident $nst:ident, )*],
        <$tag:ident $($tt:tt)*
    ) => {{
        let node = document().create_element(stringify!($tag))?;
        $n.append_child(&node)?;
        _H_attributes!([node $tag, $n $nt, $($ns $nst,)*], $($tt)*);
    }};

    // END CONTAINER ELEMENT - pop the element
    (
        [$n:ident $nt:ident, $($ns:ident $nst:ident, )*],
        </$tag:ident> $($tt:tt)*
    ) => {{
        // match again the current tag - compile time blocker
        macro_rules! match_ident {
            ($nt) => {};
            ($tag) => {compile_error!("Identifiers do not match!");};
        }
        match_ident!($tag);
        _H!([$($ns $nst,)*], $($tt)*);
    }};

    // START LITERAL
    (
        [$n:ident $nt:ident, $($ns:ident $nst:ident, )*],
        $text:literal $($tt:tt)*
    ) => {{
        $n.append_with_str_1($text)?;
        _H!([$n $nt, $($ns $nst,)*], $($tt)*);
    }};

    // START BLOCK
    (
        [$n:ident $nt:ident, $($ns:ident $nst:ident, )*],
        $b:block $($tt:tt)*
    ) => {{
        IntoNode::write(&$b, &$n)?;
        _H!([$n $nt, $($ns $nst,)*], $($tt)*);
    }};

    // END MACRO - must end with exactly 1 element
    ([$n:ident $nt:ident, ], ) => {};
}

macro_rules! _H_attributes {
    // LITERAL
    (
        [$n:ident $nt:ident, $($ns:ident $nst:ident, )*],
        $a:ident = $v:literal $($tt:tt)*
    ) => {{
        $n.set_attribute(stringify!($a), $v)?;
        _H_attributes!([$n $nt, $($ns $nst, )*], $($tt)*);
    }};

    // BLOCKS
    (
        [$n:ident $nt:ident, $($ns:ident $nst:ident, )*],
        $a:ident = $v:block $($tt:tt)*
    ) => {{
        IntoAttribute::write(&$v, &$n, stringify!($a))?;
        _H_attributes!([$n $nt, $($ns $nst, )*], $($tt)*);
    }};

    // CALLBACKS
    (
        [$n:ident $nt:ident, $($ns:ident $nst:ident, )*],
        @$a:ident = $c:block $($tt:tt)*
    ) => {{
        let closure = Closure::<dyn FnMut(_)>::new($c);
        $n.add_event_listener_with_callback(
            stringify!($a),
            closure.as_ref().unchecked_ref()
        )?;
        // necessary otherwise the closure will never get garbage collected
        Reflect::set(
            $n.as_ref(),
            &get_callback_id().into(),
            closure.as_ref()
        )?;
        closure.forget();
        _H_attributes!([$n $nt, $($ns $nst, )*], $($tt)*);
    }};

    // FLAGS
    (
        [$n:ident $nt:ident, $($ns:ident $nst:ident, )*],
        $a:ident $($tt:tt)*
    ) => {{
        $n.set_attribute(stringify!($a), "")?;
        _H_attributes!([$n $nt, $($ns $nst, )*], $($tt)*);
    }};

    // END VOID ELEMENT - pop the element
    (
        [$n:ident $nt:ident, $($ns:ident $nst:ident, )*],
        /> $($tt:tt)*
    ) => {{
        _H!([$($ns $nst, )*], $($tt)*);
    }};

    // END CONTAINER ELEMENT - keep the element
    (
        [$n:ident $nt:ident, $($ns:ident $nst:ident, )*],
        > $($tt:tt)*
    ) => {{
        _H!([$n $nt, $($ns $nst, )*], $($tt)*);
    }};
}

fn test() -> Result<(), JsValue> {
    let t = H!(<test hello="1" off ciao={"test".to_string()} @d={|_: Event| ()}/>);
    let b = vec!["a", "b"];
    let s = H!(
        "yes"
        <test dog="hello" ji>
            "ciao see you tomorrow"
            <so>
                {H!(<dd/>)}
                {format!("{} {}", 1,2+2)}
                {b.as_slice()}
                {&["s", "bbb"] as &[&str]}
            </so>
        </test>
    );
    let tt = H!(<!-- "this is an actual comment" -->);
    Ok(())
}

// #[cfg(test)]
// mod tests {
//     use super::ParseHtml;
//     use crate::{_H, _S, H};

//     #[test]
//     fn test_string_1() {
//         let res = _H!(0; test {"1"});
//         assert_eq!(res, "test 0 ");
//     }
// }

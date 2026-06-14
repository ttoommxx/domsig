use quote::quote;
use rstml::{
    node::{self, CustomNode},
    parse2,
};
use web_sys::{Comment, DocumentFragment, Node, wasm_bindgen::closure::Closure};
use web_sys::{Element, wasm_bindgen::JsValue};

use crate::utils::doc;

macro_rules! H {
    ($($t:tt)*) => {
        let tokens = quote!($($t)*);
        if let Some(nodes) = parse2(tokens) {

        }
    }
}

fn generate_fragment<C: node::CustomNode>(
    nodes: &[node::Node<C>],
) -> Result<DocumentFragment, JsValue> {
    let res = doc().create_document_fragment();
    for node in nodes {
        match node {
            node::Node::Comment(comment) => {
                let comment = doc().create_comment(&comment.value.value());
                res.append_child(&comment.into())?;
            }
            node::Node::Doctype(doctype) => {
                // TODO: complete
            }
            node::Node::Fragment(fragment) => {
                let children = generate_fragment(&fragment.children())?;
                res.append_child(&children.into())?;
            }
            node::Node::Element(element) => {
                let element = generate_node(element)?;
                res.append_child(&element.into())?;
            }
            node::Node::Block(block) => {
                // TODO: complete me
            }
            node::Node::Text(text) => {
                res.append_with_str_1(&text.value_string())?;
            }
            node::Node::RawText(raw_text) => {
                res.append_with_str_1(&raw_text.to_string_best())?;
            }
            node::Node::Custom(custom) => {
                // todo: complete me
            }
        };
    }
    Ok(res)
}

fn generate_node<C: CustomNode>(node: &node::NodeElement<C>) -> Result<Element, JsValue> {
    let tag = node.name().to_string();
    let elem = doc().create_element(&tag)?;

    // read attributes
    for attr in node.attributes() {
        match attr {
            node::NodeAttribute::Block(nodeblock) => {
                // TODO: complete me
            }
            node::NodeAttribute::Attribute(keyattr) => {
                let key = keyattr.key.to_string();
                match &keyattr.possible_value {
                    node::KeyedAttributeValue::Binding(fnbinding) => {
                        // let closure: Closure<dyn FnMut(web_sys::Event)> = Closure::new(fnbinding);
                        // TODO: complete me
                    }
                    node::KeyedAttributeValue::Value(attr_value_expr) => {
                        if let Some(value) = attr_value_expr.value_literal_string() {
                            elem.set_attribute(&key, &value)?;
                        } else {
                            return Err(JsValue::from_str("Invalid token encountered"));
                        }
                    }
                    node::KeyedAttributeValue::None => {
                        elem.set_attribute(&key, "")?;
                    }
                };
            }
        }
    }

    // parse children
    let children = generate_fragment(&node.chidlren())?;
    elem.append_child(&children.into())?;

    Ok(elem)
}

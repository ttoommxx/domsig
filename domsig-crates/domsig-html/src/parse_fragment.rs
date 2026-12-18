use std::mem;

use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::{Error, Ident, LitStr, Result, Token, parse::ParseStream};

use crate::{parse_content::parse_content, parse_node::parse_element, utils::crate_path};

//////////////////////////////////////////////////////////// TNode

pub(crate) struct TNode {
    pub(crate) node: Ident,
    pub(crate) ctx: Ident,
    pub(crate) tag: LitStr,
}

impl TNode {
    fn new(id: usize, tag: LitStr) -> Self {
        Self {
            node: Ident::new(&format!("__node_{id}"), Span::mixed_site()),
            ctx: Ident::new(&format!("__ctx_{id}"), Span::mixed_site()),
            tag,
        }
    }
}

//////////////////////////////////////////////////////////// NodeStack

pub(crate) struct NodeStack {
    doc: Ident,
    id: usize,
    tnode: TNode,
    tnode_stack: Vec<TNode>,
}

impl NodeStack {
    pub(crate) fn new() -> Self {
        Self {
            doc: Ident::new("doc", Span::mixed_site()),
            id: 0,
            tnode: TNode::new(0, LitStr::new("!", Span::mixed_site())),
            tnode_stack: Vec::new(),
        }
    }

    fn health_check(&self) -> Result<()> {
        if self.tnode.tag.value() != "!" {
            Err(Error::new(self.tnode.tag.span(), "Tag not closed"))
        } else if let Some(unclosed_node) = self.tnode_stack.last() {
            Err(Error::new(unclosed_node.tag.span(), "Tag not closed"))
        } else {
            Ok(())
        }
    }

    #[inline]
    pub(crate) fn peek(&self) -> &TNode {
        &self.tnode
    }

    #[inline]
    pub(crate) fn doc(&self) -> &Ident {
        &self.doc
    }

    pub(crate) fn new_tnode(&mut self, tag: LitStr) -> TNode {
        self.id += 1;
        TNode::new(self.id, tag)
    }

    pub(crate) fn push(&mut self, tnode: TNode) {
        let previous = mem::replace(&mut self.tnode, tnode);
        self.tnode_stack.push(previous);
    }

    pub(crate) fn pop(&mut self) -> TNode {
        let previous = self
            .tnode_stack
            .pop()
            .expect("INTERNAL ERROR: popped the fragment node");
        mem::replace(&mut self.tnode, previous)
    }
}

//////////////////////////////////////////////////////////// Parse the fragment

/// Parse input and turns it into a fragment
pub(crate) fn parse_fragment(input: ParseStream) -> Result<TokenStream> {
    // find the create path on the importer project
    let krate = crate_path("domsig");

    // add the optionality to parse as a result
    let is_result = input.peek(Token![?]);
    if is_result {
        input.parse::<Token![?]>()?;
    }

    // parse the input stream
    let mut nstack = NodeStack::new();
    let html_statement = parse_html(input, &mut nstack, &krate)?;

    let doc = nstack.doc();
    let TNode { node, ctx, .. } = nstack.peek();
    let res = quote! {
        (|| -> ::core::result::Result<
            #krate::__private::web_sys::DocumentFragment,
            #krate::__private::web_sys::wasm_bindgen::JsValue
        > {
            let #doc = #krate::utils::doc()?;
            let #node = #doc.create_document_fragment();
            let mut #ctx = #krate::templates::Ctx::new();
            #html_statement
            #ctx.attach_to_node(&#node)?;
            Ok(#node)
        })()
    };

    if is_result {
        Ok(res)
    } else {
        Ok(quote! {
            #res.expect("Could not create the node")
        })
    }
}

/// Parse the entire content of input
fn parse_html(
    input: ParseStream,
    nstack: &mut NodeStack,
    krate: &TokenStream,
) -> Result<TokenStream> {
    let mut stream = TokenStream::new();
    while !input.is_empty() {
        let new_stream = if input.peek(Token![<]) {
            parse_element(input, nstack, krate)?
        } else {
            parse_content(input, nstack, krate)?
        };
        stream.extend(new_stream);
    }
    nstack.health_check()?;
    Ok(stream)
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use quote::quote;

    use crate::{parse_fragment::parse_html, utils::tests::test_parser};

    #[test]
    fn parse_simple() {
        let input = quote!(<div></div>);
        let res = test_parser(parse_html)(input);
        assert_matches!(res, Ok(_));
        let res = res.unwrap();
        let q = quote!(#res).to_string();
        assert!(q.contains("doc . create_element"));
        assert!(q.contains("append_child"));
    }

    #[test]
    fn parse_simple_void() {
        let input = quote!(<img/>);
        let res = test_parser(parse_html)(input);
        assert_matches!(res, Ok(_));
        let res = res.unwrap();
        let q = quote!(#res).to_string();
        assert!(q.contains("doc . create_element"));
        assert!(q.contains("append_child"));
    }

    #[test]
    fn parse_expression() {
        let input = quote!({ expression });
        let res = test_parser(parse_html)(input);
        assert_matches!(res, Ok(_));
        let res = res.unwrap();
        let q = quote!(#res).to_string();
        assert!(q.contains("{ expression }"));
    }

    #[test]
    fn parse_literal() {
        let input = quote!("literal");
        let res = test_parser(parse_html)(input);
        assert_matches!(res, Ok(_));
        let res = res.unwrap();
        let q = quote!(#res).to_string();
        assert!(q.contains(r#""literal""#));
    }

    #[test]
    fn parse_nested() {
        let input = quote!(<div><p></p></div>);
        let res = test_parser(parse_html)(input);
        assert_matches!(res, Ok(_));
        let res = res.unwrap();
        let q = quote!(#res).to_string();
        assert_eq!(q.matches("doc . create_element").count(), 2);
    }

    #[test]
    fn parse_nested_expression() {
        let input = quote!(<div>{ test }<p>{ another_test }</p></div>);
        let res = test_parser(parse_html)(input);
        assert_matches!(res, Ok(_));
        let res = res.unwrap();
        let q = quote!(#res).to_string();
        assert_eq!(q.matches("doc . create_element").count(), 2);
        assert!(q.contains("{ test }"));
        assert!(q.contains("{ another_test }"));
    }

    #[test]
    fn parse_siblings() {
        let input = quote!(<div></div><img/>);
        let res = test_parser(parse_html)(input);
        assert_matches!(res, Ok(_));
        let res = res.unwrap();
        let q = quote!(#res).to_string();
        assert_eq!(q.matches("doc . create_element").count(), 2);
    }

    #[test]
    fn not_parse_end() {
        let input = quote!(</p>);
        let res = test_parser(parse_html)(input);
        assert_matches!(res, Err(_));
    }

    #[test]
    fn not_parse_end_no_tag() {
        let input = quote!(/>);
        let res = test_parser(parse_html)(input);
        assert_matches!(res, Err(_));
    }

    #[test]
    fn parse_complex() {
        let input = quote!({ 1 }<tommaso>"test"</tommaso><img/>"yeye"<span>{ 1 + ciao }</span>);
        let res = test_parser(parse_html)(input);
        assert_matches!(res, Ok(_));
        let res = res.unwrap();
        let q = quote!(#res).to_string();
        assert_eq!(q.matches("doc . create_element").count(), 3);
        assert!(q.contains("{ 1 }"));
        assert!(q.contains(r#""yeye""#));
    }
}

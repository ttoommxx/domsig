use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::{Error, Ident, LitStr, Result, Token, parse::ParseStream};

use crate::{parse_content::parse_content, parse_node::parse_element};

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

//////////////////////////////////////////////////////////// TNodeStack

pub(crate) struct TNodeStack {
    doc: Ident,
    id: usize,
    tnode_stack: Vec<TNode>,
}

impl TNodeStack {
    fn new() -> Self {
        // TODO: as id just use the length instead of an increasing ID
        Self {
            doc: Ident::new("doc", Span::mixed_site()),
            id: 0,
            tnode_stack: vec![TNode::new(0, LitStr::new("!", Span::mixed_site()))],
        }
    }

    fn is_healthy(&self) -> Result<()> {
        match self.tnode_stack.len() {
            0 => panic!("INTERNAL ERROR: unsupported state, ended iteration with 0 elements"),
            1 => Ok(()),
            n => {
                let mut error = Error::new(Span::call_site(), "Improper html");
                for tnode in &self.tnode_stack[1..n] {
                    error.combine(Error::new(
                        tnode.tag.span(),
                        "This html has not been closed",
                    ));
                }
                Err(error)
            }
        }
    }

    #[inline]
    pub(crate) fn peek(&self) -> &TNode {
        &self
            .tnode_stack
            .last()
            .expect("INTERNAL ERROR: could not find a node in the stack")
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
        self.tnode_stack.push(tnode);
    }

    pub(crate) fn pop(&mut self) -> TNode {
        assert!(
            self.tnode_stack.len() > 1,
            "INTERNAL ERROR: popped the fragment node"
        );
        self.tnode_stack.pop().unwrap()
    }
}

//////////////////////////////////////////////////////////// Parse the fragment

/// Parse input and turns it into a fragment
pub(crate) fn parse_fragment(input: ParseStream) -> Result<TokenStream> {
    let is_result = input.peek(Token![?]);
    if is_result {
        input.parse::<Token![?]>()?;
    }

    // parse the input stream
    let mut nstack = TNodeStack::new();
    let content = parse_html(input, &mut nstack)?;
    nstack.is_healthy()?;

    let doc = nstack.doc();
    let node = &nstack.peek().node;
    let ctx = &nstack.peek().ctx;
    let res = quote! {
        (|| -> ::core::result::Result<
            ::web_sys::DocumentFragment,
            ::web_sys::wasm_bindgen::JsValue
        > {
            let #doc = ::jrs_plus::utils::doc()?;
            let #node = #doc.create_document_fragment();
            let mut #ctx = ::jrs_plus::templates::Ctx::new();
            #content;
            #ctx.attach_to_parent(&#node)?;
            Ok(#node)
        })()
    };

    if is_result {
        Ok(res)
    } else {
        Ok(quote! {
            (#res).expect("Could not create the node")
        })
    }
}

/// Parse the entire content of input
fn parse_html(input: ParseStream, nstack: &mut TNodeStack) -> Result<TokenStream> {
    let mut stream = TokenStream::new();
    while !input.is_empty() {
        let new_stream = if input.peek(Token![<]) {
            parse_element(input, nstack)?
        } else {
            parse_content(input, nstack)?
        };
        stream.extend(new_stream);
    }
    Ok(stream)
}

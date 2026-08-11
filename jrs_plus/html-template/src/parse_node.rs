use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::{Error, Result, Token, parse::ParseStream, spanned::Spanned};

use crate::{
    parse_attribute::parse_attributes,
    parse_fragment::TNodeStack,
    utils::{LiteralString, RuntimeString},
};

/// Parse an element, an element starts with `<`.
pub(crate) fn parse_element(input: ParseStream, nstack: &mut TNodeStack) -> Result<TokenStream> {
    input.parse::<Token![<]>()?;
    if input.peek(Token![!]) {
        // right now we only support comments when encountering a "!"
        parse_comment(input, nstack)
    } else if input.peek(Token![/]) {
        parse_end_node(input, nstack)
    } else {
        parse_new_node(input, nstack)
    }
}

/// Parse a comment, a comment is of the form `(<)!-- #text -->`
/// where #text is a runtime string.
fn parse_comment(input: ParseStream, nstack: &mut TNodeStack) -> Result<TokenStream> {
    // parse the node
    input.parse::<Token![!]>()?;
    input.parse::<Token![-]>()?;
    input.parse::<Token![-]>()?;
    let text = RuntimeString::from_stream(input)?.to_stream_cow_str();
    input.parse::<Token![-]>()?;
    input.parse::<Token![-]>()?;
    input.parse::<Token![>]>()?;

    // create the stream
    let text_span = text.span();
    let doc = nstack.doc();
    let node = &nstack.peek().node;
    Ok(quote_spanned! {
        text_span => {
            let text = #text; // evalute in case it is an expression
            let comment = #doc.create_comment(&text);
            #node.append_child(&comment)?;
        }
    })
}

/// Parse the end of an element.
/// An element ends with `(<)/ #tag >`
/// where #tag is a LiteralString and must match the opening tag.
///
/// We pop the stack.
fn parse_end_node(input: ParseStream, nstack: &mut TNodeStack) -> Result<TokenStream> {
    input.parse::<Token![/]>()?;
    let close_tag = LiteralString::from_stream(input)?;
    input.parse::<Token![>]>()?;

    let open_tag = &nstack.peek().tag;
    if close_tag.value() == open_tag.value() {
        // if the tags coincide attach ctx
        let tnode = nstack.pop();
        let ctx = tnode.ctx;
        let node = tnode.node;
        Ok(quote! {
            #ctx.attach_to_parent(&#node)?;
        })
    } else {
        // otherwise return an error to the user
        let mut error = Error::new(
            open_tag.span(),
            format!("Open tag should be the value {}", open_tag.value()),
        );
        error.combine(Error::new(
            close_tag.span(),
            format!("not the value {}", close_tag.value()),
        ));
        Err(error)
    }
}

/// Parse a new node.
/// A node starts with `(<) #tag`.
///
/// After parsing the node, parse its attributes.
///
/// We push to the stack.
fn parse_new_node(input: ParseStream, nstack: &mut TNodeStack) -> Result<TokenStream> {
    // parse input
    let open_tag = LiteralString::from_stream(input)?;

    // new node variables
    let new_tag = LiteralString::to_stream_cow_str(&open_tag);
    let new_tnode = nstack.new_tnode(open_tag);
    let new_node = &new_tnode.node;
    let new_ctx = &new_tnode.ctx;

    // current node variables
    let doc = nstack.doc();
    let node = &nstack.peek().node;
    let mut stream = quote! {
        let #new_node = #doc.create_element((#new_tag).as_ref())?;
        #node.append_child(&#new_node)?;
        let mut #new_ctx = ::jrs_plus::templates::Ctx::new();
    };
    nstack.push(new_tnode);

    // parse attributes
    let stream_attributes = parse_attributes(input, nstack)?;
    stream.extend(stream_attributes);

    Ok(stream)
}

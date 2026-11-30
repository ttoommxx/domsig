use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::{Error, Result, Token, parse::ParseStream, spanned::Spanned};

use crate::{
    parse_attribute::parse_attributes,
    parse_fragment::{NodeStack, TNode},
    utils::{parse_expression_literal, parse_static_string},
};

/// Parse an element, an element starts with `<`.
/// Notice that this also includes end of elements `</ #tag >`
pub(crate) fn parse_element(
    input: ParseStream,
    nstack: &mut NodeStack,
    krate: &TokenStream,
) -> Result<TokenStream> {
    input.parse::<Token![<]>()?;
    if input.peek(Token![!]) {
        parse_comment(input, nstack, krate) // `<!--`
    } else if input.peek(Token![/]) {
        parse_end_node(input, nstack, krate) // `</`
    } else {
        parse_new_node(input, nstack, krate) // `<`
    }
}

/// Parse a comment, a comment is of the form `(<)!-- #text -->`
/// where #text is a runtime string.
fn parse_comment(
    input: ParseStream,
    nstack: &mut NodeStack,
    _krate: &TokenStream,
) -> Result<TokenStream> {
    // parse the node
    input.parse::<Token![!]>()?;
    input.parse::<Token![-]>()?;
    input.parse::<Token![-]>()?;
    let text = parse_expression_literal(input)?;
    input.parse::<Token![-]>()?;
    input.parse::<Token![-]>()?;
    input.parse::<Token![>]>()?;

    // create the stream
    let text_span = text.span();
    let doc = nstack.doc();
    let node = &nstack.peek().node;
    Ok(quote_spanned! {
        text_span => {
            #[allow(clippy::useless_asref)]
            let comment = #doc.create_comment((#text).as_ref());
            #node.append_child(&comment)?;
        }
    })
}

/// Parse the end of an element.
/// An element ends with `(<)/ #tag >`
/// where #tag is a LiteralString and must match the opening tag.
///
/// We pop the stack.
fn parse_end_node(
    input: ParseStream,
    nstack: &mut NodeStack,
    _krate: &TokenStream,
) -> Result<TokenStream> {
    input.parse::<Token![/]>()?;
    let close_tag = parse_static_string(input)?;
    input.parse::<Token![>]>()?;

    let open_tag = &nstack.peek().tag;
    let open_tag_value = open_tag.value();
    if open_tag_value == "!" {
        // if we reach the initial input it means we have closed a node too early
        Err(Error::new(
            input.span(),
            "Cannot close an element when no element has been opened",
        ))
    } else if close_tag.value() == open_tag_value {
        // if the tags coincide attach ctx
        let TNode { node, ctx, tag } = nstack.pop();
        Ok(quote! {
            #ctx.attach_to_node(&#node)?;
            ::core::mem::drop(#node);
            ::core::mem::drop(#tag);
        })
    } else {
        // otherwise return an error to the user
        let mut error = Error::new(
            open_tag.span(),
            format!("Open tag should be the value {}", open_tag_value),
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
fn parse_new_node(
    input: ParseStream,
    nstack: &mut NodeStack,
    krate: &TokenStream,
) -> Result<TokenStream> {
    // parse input
    let open_tag = parse_static_string(input)?;

    // new node variables
    let new_tnode = nstack.new_tnode(open_tag);
    let TNode {
        node: new_node,
        ctx: new_ctx,
        tag: new_tag,
    } = &new_tnode;

    // current node variables
    let doc = nstack.doc();
    let node = &nstack.peek().node;
    let mut stream = quote! {
        let #new_node = #doc.create_element(#new_tag)?;
        #node.append_child(&#new_node)?;
        let mut #new_ctx = #krate::templates::Ctx::new();
    };

    // update the node stack
    nstack.push(new_tnode);

    // parse attributes
    let stream_attributes = parse_attributes(input, nstack, krate)?;
    stream.extend(stream_attributes);

    Ok(stream)
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use quote::quote;

    use crate::{
        parse_node::{parse_comment, parse_new_node},
        utils::tests::test_parser,
    };

    #[test]
    fn test_parse_comment() {
        let input = quote!(!-- { "test" } -->);
        let res = test_parser(parse_comment)(input);
        assert_matches!(res, Ok(_));
        let res = res.unwrap();
        let q = quote!(#res).to_string();
        assert!(q.contains("doc . create_comment"));
        assert!(q.contains("append_child"));
    }

    #[test]
    fn parse_parse_new_node() {
        let input = quote!(tt>);
        let res = test_parser(parse_new_node)(input);
        assert_matches!(res, Ok(_));
        let res = res.unwrap();
        let q = quote!(#res).to_string();
        assert!(q.contains("doc . create_element"));
        assert!(q.contains("append_child"));
    }
}

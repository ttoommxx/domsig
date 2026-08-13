use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::{Error, Result, Token, parse::ParseStream, spanned::Spanned};

use crate::{
    parse_attribute::parse_attributes,
    parse_fragment::NodeStack,
    utils::{DynamicString, StaticString},
};

/// Parse an element, an element starts with `<`.
/// Notice that this also includes end of elements `</ #tag >`
pub(crate) fn parse_element(input: ParseStream, nstack: &mut NodeStack) -> Result<TokenStream> {
    if Comment::is(input) {
        Comment::parse(input, nstack) // `<!--`
    } else if EndNode::is(input) {
        EndNode::parse(input, nstack) // `</`
    } else if NewNode::is(input) {
        NewNode::parse(input, nstack) // `<`
    } else {
        Err(Error::new(
            input.span(),
            "Token not recognized, a node should start with <",
        ))
    }
}

/// Parse a comment, a comment is of the form `(<)!-- #text -->`
/// where #text is a runtime string.
struct Comment;

impl Comment {
    fn is(input: ParseStream) -> bool {
        input.peek(Token![<]) && input.peek2(Token![!]) && input.peek3(Token![-])
    }

    fn parse(input: ParseStream, nstack: &mut NodeStack) -> Result<TokenStream> {
        // parse the node
        input.parse::<Token![<]>()?;
        input.parse::<Token![!]>()?;
        input.parse::<Token![-]>()?;
        input.parse::<Token![-]>()?;
        let text = DynamicString::parse(input)?;
        input.parse::<Token![-]>()?;
        input.parse::<Token![-]>()?;
        input.parse::<Token![>]>()?;

        // create the stream
        let text_span = text.span();
        let doc = nstack.doc();
        let node = &nstack.peek().node;
        Ok(quote_spanned! {
            text_span => {
                let comment = #doc.create_comment((#text).as_ref());
                #node.append_child(&comment)?;
            }
        })
    }
}

/// Parse the end of an element.
/// An element ends with `(<)/ #tag >`
/// where #tag is a LiteralString and must match the opening tag.
///
/// We pop the stack.
struct EndNode;

impl EndNode {
    fn is(input: ParseStream) -> bool {
        input.peek(Token![<]) && input.peek2(Token![/])
    }

    fn parse(input: ParseStream, nstack: &mut NodeStack) -> Result<TokenStream> {
        input.parse::<Token![<]>()?;
        input.parse::<Token![/]>()?;
        let close_tag = StaticString::parse(input)?;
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
                format!("Open tag should be the value {}", open_tag_value),
            );
            error.combine(Error::new(
                close_tag.span(),
                format!("not the value {}", close_tag.value()),
            ));
            Err(error)
        }
    }
}

/// Parse a new node.
/// A node starts with `(<) #tag`.
///
/// After parsing the node, parse its attributes.
///
/// We push to the stack.
struct NewNode;

impl NewNode {
    fn is(input: ParseStream) -> bool {
        input.peek(Token![<]) && StaticString::is::<2>(input)
    }

    fn parse(input: ParseStream, nstack: &mut NodeStack) -> Result<TokenStream> {
        // parse input
        input.parse::<Token![<]>()?;
        let open_tag = StaticString::parse(input)?;

        // new node variables
        let new_tnode = nstack.new_tnode(open_tag);
        let new_node = &new_tnode.node;
        let new_ctx = &new_tnode.ctx;
        let new_tag = &new_tnode.tag;

        // current node variables
        let doc = nstack.doc();
        let node = &nstack.peek().node;
        let mut stream = quote! {
            let new_tag = ::std::borrow::Cow::<'static, str>::from(#new_tag);
            let #new_node = #doc.create_element(new_tag.as_ref())?;
            #node.append_child(&#new_node)?;
            let mut #new_ctx = ::jrs_plus::templates::Ctx::new();
        };

        // update the node stack
        nstack.push(new_tnode);

        // parse attributes
        let stream_attributes = parse_attributes(input, nstack)?;
        stream.extend(stream_attributes);

        Ok(stream)
    }
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use quote::quote;

    use crate::{
        parse_node::{Comment, NewNode},
        utils::tests::test_parser,
    };

    #[test]
    fn parse_comment() {
        let input = quote!(<!-- { "test" } -->);
        let res = test_parser(Comment::parse)(input);
        assert_matches!(res, Ok(_));
        let res = res.unwrap();
        let q = quote!(#res).to_string();
        assert!(q.contains("doc . create_comment"));
        assert!(q.contains("append_child"));
    }

    #[test]
    fn parse_start_node() {
        let input = quote!(<tt>);
        let res = test_parser(NewNode::parse)(input);
        assert_matches!(res, Ok(_));
        let res = res.unwrap();
        let q = quote!(#res).to_string();
        assert!(q.contains("doc . create_element"));
        assert!(q.contains("append_child"));
    }
}

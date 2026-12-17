use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::{Result, Token, parse::ParseStream, spanned::Spanned};

use crate::{
    parse_fragment::{NodeStack, TNode},
    utils::{parse_dynamic_attribute, parse_expression_literal},
};

/// Parse an element attributes.
pub(crate) fn parse_attributes(
    input: ParseStream,
    nstack: &mut NodeStack,
    krate: &TokenStream,
) -> Result<TokenStream> {
    let mut stream = TokenStream::new();
    let mut is_finished = false;
    while !is_finished && !input.is_empty() {
        let attr_stream = if input.peek(Token![/]) {
            is_finished = true;
            parse_end_void_element(input, nstack, krate) // `/>`
        } else if input.peek(Token![>]) {
            is_finished = true;
            parse_end_attributes(input, nstack, krate) // `>`
        } else {
            parse_attribute_value(input, nstack, krate) // `#key = #value` or just `#key`
        };
        stream.extend(attr_stream?);
    }
    Ok(stream)
}

/// Parse the end of a void element. A void element ends with `/>`.
///
/// We pop the stack.
fn parse_end_void_element(
    input: ParseStream,
    nstack: &mut NodeStack,
    _krate: &TokenStream,
) -> Result<TokenStream> {
    input.parse::<Token![/]>()?;
    input.parse::<Token![>]>()?;
    let TNode { node, ctx, tag } = nstack.pop();
    Ok(quote! {
        #ctx.attach_to_node(&#node)?;
        ::core::mem::drop(#node);
        ::core::mem::drop(#tag);
    })
}

/// End of attributes of an element. The attributes end with `>`.
fn parse_end_attributes(
    input: ParseStream,
    _nstack: &mut NodeStack,
    _krate: &TokenStream,
) -> Result<TokenStream> {
    input.parse::<Token![>]>()?;
    Ok(TokenStream::new())
}

/// Parse an attribute.
///
/// An attribute can either be of the form `#key` or `#key = #value`.
fn parse_attribute_value(
    input: ParseStream,
    nstack: &mut NodeStack,
    krate: &TokenStream,
) -> Result<TokenStream> {
    let TNode { node, ctx, .. } = nstack.peek();
    let key = parse_dynamic_attribute(input)?;
    if input.peek(Token![=]) {
        input.parse::<Token![=]>()?;
        let value = parse_expression_literal(input)?;
        let value_span = value.span();
        Ok(quote_spanned! {
            value_span => {
                let key = #key;
                let value = #value;
                #[allow(clippy::useless_asref)]
                #krate::templates::ParseAttr::adapt(value, &#node, key.as_ref(), &mut #ctx)?;
            }
        })
    } else {
        let key_span = key.span();
        Ok(quote_spanned! {
            key_span => {
                let key = #key;
                #krate::templates::ParseAttrExpr::adapt(key, &#node, &mut #ctx)?;
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use quote::quote;

    use crate::{
        parse_attribute::{parse_attribute_value, parse_end_void_element},
        utils::tests::test_parser,
    };

    #[test]
    #[should_panic = "popped the fragment node"]
    fn test_parse_end_void_element() {
        let input = quote!(/>);
        let res = test_parser(parse_end_void_element)(input);
        assert_matches!(res, Err(_));
    }

    #[test]
    fn test_parse_attribute_ident_block() {
        let input = quote!(a = { 1 + ciao });
        let res = test_parser(parse_attribute_value)(input);
        assert_matches!(res, Ok(_));
        let q = res.unwrap().to_string();
        assert!(q.contains("{ 1 + ciao }"));
    }

    #[test]
    fn test_parse_attribute_literal_literal() {
        let input = quote!("a" = "b");
        let res = test_parser(parse_attribute_value)(input);
        assert_matches!(res, Ok(_));
        let q = res.unwrap().to_string();
        assert!(q.contains(r#""b""#));
    }

    #[test]
    fn test_parse_attribute_block() {
        let input = quote!({
            11;
            ll;
        });
        let res = test_parser(parse_attribute_value)(input);
        assert_matches!(res, Ok(_));
        let q = res.unwrap().to_string();
        assert!(q.contains("{ 11 ; ll ; }"));
    }

    #[test]
    fn test_parse_attribute_str() {
        let input = quote!("oh yeah!");
        let res = test_parser(parse_attribute_value)(input);
        assert_matches!(res, Ok(_));
        let q = res.unwrap().to_string();
        assert!(q.contains("oh yeah!"));
    }
}

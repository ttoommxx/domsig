use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::{Result, Token, parse::ParseStream, spanned::Spanned};

use crate::{
    parse_fragment::{NodeStack, TNode},
    utils::{parse_block_expression, parse_dynamic_string},
};

/// Parse an element attributes.
pub(crate) fn parse_attributes(input: ParseStream, nstack: &mut NodeStack) -> Result<TokenStream> {
    let mut stream = TokenStream::new();
    let mut is_finished = false;
    while !is_finished && !input.is_empty() {
        let attr_stream = if input.peek(Token![/]) {
            is_finished = true;
            parse_end_void_element(input, nstack) // `/>`
        } else if input.peek(Token![>]) {
            is_finished = true;
            parse_end_attributes(input, nstack) // `>`
        } else if input.peek2(Token![=]) {
            parse_attribute_key_value(input, nstack) // `#key = #value`
        } else {
            parse_attribute_expression(input, nstack) // `"literal string"` or `{ #expression }`
        };
        stream.extend(attr_stream?);
    }
    Ok(stream)
}

/// Parse the end of a void element. A void element ends with `/>`.
///
/// We pop the stack.
fn parse_end_void_element(input: ParseStream, nstack: &mut NodeStack) -> Result<TokenStream> {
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
fn parse_end_attributes(input: ParseStream, _nstack: &mut NodeStack) -> Result<TokenStream> {
    input.parse::<Token![>]>()?;
    Ok(TokenStream::new())
}

/// Parse a key value attribute.
///
/// A key value attribute is of the form `#key = #value`, where #key is a RuntimeString and #value is an Expr.
fn parse_attribute_key_value(input: ParseStream, nstack: &mut NodeStack) -> Result<TokenStream> {
    let key = parse_dynamic_string(input)?;
    input.parse::<Token![=]>()?;
    let value = parse_block_expression(input)?;
    let value_span = value.span();
    let TNode { node, ctx, .. } = nstack.peek();
    Ok(quote_spanned! {
        value_span => {
            let value = #value;
            ::jrs_plus::templates::ParseAttr::adapt(value, &#node, (#key).as_ref(), &mut #ctx)?;
        }
    })
}

/// Parse an attribute expression. An attribute expression is just a braced expression.
fn parse_attribute_expression(input: ParseStream, nstack: &mut NodeStack) -> Result<TokenStream> {
    let value = parse_block_expression(input)?;
    let value_span = value.span();
    let TNode { node, ctx, .. } = nstack.peek();
    Ok(quote_spanned! {
        value_span => {
            let value = #value;
            ::jrs_plus::templates::ParseAttrExpr::adapt(value, &#node, &mut #ctx)?;
        }
    })
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use quote::quote;

    use crate::{
        parse_attribute::{
            parse_attribute_expression, parse_attribute_key_value, parse_end_void_element,
        },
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
        let res = test_parser(parse_attribute_key_value)(input);
        assert_matches!(res, Ok(_));
        let q = res.unwrap().to_string();
        assert!(q.contains("{ 1 + ciao }"));
    }

    #[test]
    fn test_parse_attribute_literal_literal() {
        let input = quote!("a" = "b");
        let res = test_parser(parse_attribute_key_value)(input);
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
        let res = test_parser(parse_attribute_expression)(input);
        assert_matches!(res, Ok(_));
        let q = res.unwrap().to_string();
        assert!(q.contains("{ 11 ; ll ; }"));
    }

    #[test]
    fn test_parse_attribute_str() {
        let input = quote!("oh yeah!");
        let res = test_parser(parse_attribute_expression)(input);
        assert_matches!(res, Ok(_));
        let q = res.unwrap().to_string();
        assert!(q.contains("oh yeah!"));
    }
}

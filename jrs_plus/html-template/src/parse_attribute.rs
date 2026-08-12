use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::{Error, LitStr, Result, Token, parse::ParseStream, spanned::Spanned, token::Brace};

use crate::{
    parse_fragment::TNodeStack,
    utils::{parse_block_expression, parse_runtime_string},
};

/// Parse an element attributes.
pub(crate) fn parse_attributes(input: ParseStream, nstack: &mut TNodeStack) -> Result<TokenStream> {
    let mut stream = TokenStream::new();
    let mut is_finished = false;
    while !input.is_empty() && !is_finished {
        let attr_stream = if input.peek(Token![/]) && input.peek2(Token![>]) {
            is_finished = true;
            parse_end_void_element(input, nstack)
        } else if input.peek(Token![>]) {
            is_finished = true;
            parse_end_attributes_element(input, nstack)
        } else if input.peek2(Token![=]) {
            parse_attribute_key_value(input, nstack)
        } else if input.peek(Brace) || input.peek(LitStr) {
            parse_attribute_expression(input, nstack)
        } else {
            Err(Error::new(
                input.span(),
                "Pass \"/>\", \">\", a braced expression or \"key = value\"",
            ))
        };
        stream.extend(attr_stream?);
    }
    Ok(stream)
}

/// Parse the end of a void element.
/// A void element ends with `/>`.
///
/// We pop the stack.
fn parse_end_void_element(input: ParseStream, nstack: &mut TNodeStack) -> Result<TokenStream> {
    input.parse::<Token![/]>()?;
    input.parse::<Token![>]>()?;
    let tnode = nstack.pop();
    let node = &tnode.node;
    let ctx = &tnode.ctx;
    Ok(quote! {
        #ctx.attach_to_parent(&#node)?;
    })
}

/// End of attributes of an element.
/// The attributes end with `>`.
fn parse_end_attributes_element(
    input: ParseStream,
    _nstack: &mut TNodeStack,
) -> Result<TokenStream> {
    input.parse::<Token![>]>()?;
    Ok(TokenStream::new())
}

/// Parse an attribute expression.
/// An attribute expression is just a braced expression.
fn parse_attribute_expression(input: ParseStream, nstack: &mut TNodeStack) -> Result<TokenStream> {
    let value = parse_block_expression(input)?;
    let value_span = value.span();
    let node = &nstack.peek().node;
    let ctx = &nstack.peek().ctx;
    Ok(quote_spanned! {
        value_span => {
            let value = #value;
            ::jrs_plus::templates::ParseAttrExpr::adapt(value, &#node, &mut #ctx)?;
        }
    })
}

/// Parse a key value attribute.
/// A key value attribute is of the form `#key = #value`,
/// where #key is a RuntimeString and #value is an Expr.
fn parse_attribute_key_value(input: ParseStream, nstack: &mut TNodeStack) -> Result<TokenStream> {
    let key = parse_runtime_string(input)?;
    input.parse::<Token![=]>()?;
    let value = parse_block_expression(input)?;
    let value_span = value.span();
    let node = &nstack.peek().node;
    let ctx = &nstack.peek().ctx;
    Ok(quote_spanned! {
        value_span => {
            let value = #value;
            ::jrs_plus::templates::ParseAttr::adapt(value, &#node, (#key).as_ref(), &mut #ctx)?;
        }
    })
}

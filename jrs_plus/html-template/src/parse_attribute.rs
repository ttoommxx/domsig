use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::{Error, Result, Token, parse::ParseStream, spanned::Spanned};

use crate::{
    parse_fragment::NodeStack,
    utils::{BlockExpression, DynamicString},
};

/// Parse an element attributes.
pub(crate) fn parse_attributes(input: ParseStream, nstack: &mut NodeStack) -> Result<TokenStream> {
    let mut stream = TokenStream::new();
    let mut is_finished = false;
    while !is_finished && !input.is_empty() {
        let attr_stream = if EnvVoidElement::is(input) {
            is_finished = true;
            EnvVoidElement::parse(input, nstack) // `/>`
        } else if EndAttributes::is(input) {
            is_finished = true;
            EndAttributes::parse(input, nstack) // `>`
        } else if AttributeKeyValue::is(input) {
            AttributeKeyValue::parse(input, nstack) // `#key = #value`
        } else if AttributeExpression::is(input) {
            AttributeExpression::parse(input, nstack) // `"literal string"` or `{ #expression }`
        } else {
            Err(Error::new(
                input.span(),
                r#"Pass "/>", ">", "{ braced expression }" or "key = value""#,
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
struct EnvVoidElement;

impl EnvVoidElement {
    fn is(input: ParseStream) -> bool {
        input.peek(Token![/]) && input.peek2(Token![>])
    }

    fn parse(input: ParseStream, nstack: &mut NodeStack) -> Result<TokenStream> {
        input.parse::<Token![/]>()?;
        input.parse::<Token![>]>()?;
        let tnode = nstack.pop();
        let node = &tnode.node;
        let ctx = &tnode.ctx;
        Ok(quote! {
            #ctx.attach_to_parent(&#node)?;
        })
    }
}

/// End of attributes of an element.
/// The attributes end with `>`.
struct EndAttributes;

impl EndAttributes {
    fn is(input: ParseStream) -> bool {
        input.peek(Token![>])
    }

    fn parse(input: ParseStream, _nstack: &mut NodeStack) -> Result<TokenStream> {
        input.parse::<Token![>]>()?;
        Ok(TokenStream::new())
    }
}

/// Parse a key value attribute.
/// A key value attribute is of the form `#key = #value`,
/// where #key is a RuntimeString and #value is an Expr.
struct AttributeKeyValue;

impl AttributeKeyValue {
    fn is(input: ParseStream) -> bool {
        DynamicString::is::<1>(input) && input.peek2(Token![=])
    }

    fn parse(input: ParseStream, nstack: &mut NodeStack) -> Result<TokenStream> {
        let key = DynamicString::parse(input)?;
        input.parse::<Token![=]>()?;
        let value = BlockExpression::parse(input)?;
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
}

/// Parse an attribute expression.
/// An attribute expression is just a braced expression.
struct AttributeExpression;

impl AttributeExpression {
    fn is(input: ParseStream) -> bool {
        BlockExpression::is::<1>(input)
    }

    fn parse(input: ParseStream, nstack: &mut NodeStack) -> Result<TokenStream> {
        let value = BlockExpression::parse(input)?;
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
}

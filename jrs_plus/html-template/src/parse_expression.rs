use proc_macro2::TokenStream;
use quote::quote_spanned;
use syn::{Error, Expr, LitStr, Result, parse::ParseStream, spanned::Spanned, token::Brace};

use crate::parse_fragment::TNodeStack;

/// Parse content.
/// Content is either a string literal or a braced expression.
pub(crate) fn parse_content(input: ParseStream, nstack: &mut TNodeStack) -> Result<TokenStream> {
    let node = &nstack.peek().node;
    let ctx = &nstack.peek().ctx;
    if input.peek(LitStr) || input.peek(Brace) {
        let expr: Expr = input.parse()?;
        let expr_span = expr.span();
        Ok(quote_spanned! {
            expr_span => {
                ::jrs_plus::templates::ParseNode::adapt(#expr, &#node, &mut #ctx)?;
            }
        })
    } else {
        Err(Error::new(
            input.span(),
            "Token not recognized, pass a string literal or a braced expression.",
        ))
    }
}

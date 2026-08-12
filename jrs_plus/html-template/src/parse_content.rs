use proc_macro2::TokenStream;
use quote::quote_spanned;
use syn::{Block, Error, LitStr, Result, parse::ParseStream, spanned::Spanned, token::Brace};

use crate::parse_fragment::TNodeStack;

/// Parse content.
/// Content is either a string literal or a braced expression.
pub(crate) fn parse_content(input: ParseStream, nstack: &mut TNodeStack) -> Result<TokenStream> {
    let node = &nstack.peek().node;
    let ctx = &nstack.peek().ctx;
    if input.peek(LitStr) {
        let litstr: LitStr = input.parse()?;
        let litstr_span = litstr.span();
        Ok(quote_spanned! {
            litstr_span => {
                ::jrs_plus::templates::ParseNode::adapt(#litstr, &#node, &mut #ctx)?;
            }
        })
    } else if input.peek(Brace) {
        let block: Block = input.parse()?;
        let block_span = block.span();
        Ok(quote_spanned! {
            block_span => {
                let block = #block;
                ::jrs_plus::templates::ParseNode::adapt(block, &#node, &mut #ctx)?;
            }
        })
    } else {
        Err(Error::new(
            input.span(),
            "Pass a string literal or a braced expression.",
        ))
    }
}

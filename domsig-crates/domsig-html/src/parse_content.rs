use proc_macro2::TokenStream;
use quote::quote_spanned;
use syn::{Result, parse::ParseStream, spanned::Spanned};

use crate::{
    parse_fragment::{NodeStack, TNode},
    utils::parse_expression_literal,
};

/// Parse content.
/// Content is either a string literal or a braced expression.
pub(crate) fn parse_content(
    input: ParseStream,
    nstack: &mut NodeStack,
    krate: &TokenStream,
) -> Result<TokenStream> {
    let value = parse_expression_literal(input)?;
    let value_span = value.span();
    let TNode { node, ctx, .. } = nstack.peek();
    Ok(quote_spanned! {
        value_span => {
            let value = #value;
            #krate::templates::ParseNode::adapt(value, &#node, &mut #ctx)?;
        }
    })
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use quote::quote;

    use crate::{parse_content::parse_content, utils::tests::test_parser};

    #[test]
    fn parse_block() {
        let input = quote!({
            let a = 1;
            a.to_string()
        });
        let res = test_parser(parse_content)(input);
        assert_matches!(res, Ok(_));
        let res = res.unwrap();
        let q = quote!(#res).to_string();
        assert!(q.contains("let value ="));
        assert!(q.contains("a . to_string ()"));
        assert!(q.contains("ParseNode :: adapt"));
    }

    #[test]
    fn parse_string_literal() {
        let input = quote!("hello kitty");
        let res = test_parser(parse_content)(input);
        assert_matches!(res, Ok(_));
        let res = res.unwrap();
        let q = quote!(#res).to_string();
        assert!(q.contains("hello kitty"));
    }
}

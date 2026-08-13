use syn::{
    Block, Error, Expr, Ident, LitStr, Result, parse::ParseStream, parse_quote, token::Brace,
};

/// Convert an identifier (Ident), string literal (LitStr) or block (Block) to an expression.
pub(crate) struct DynamicString;

impl DynamicString {
    pub(crate) fn is<const N: usize>(input: ParseStream) -> bool {
        const {
            assert!(N >= 1 && N <= 3);
        }
        match N {
            1 => input.peek(Ident) || input.peek(LitStr) || input.peek(Brace),
            2 => input.peek2(Ident) || input.peek2(LitStr) || input.peek2(Brace),
            3 => input.peek3(Ident) || input.peek3(LitStr) || input.peek3(Brace),
            _ => unreachable!(),
        }
    }

    pub(crate) fn parse(input: ParseStream) -> Result<Expr> {
        if input.peek(Ident) {
            let ident: Ident = input.parse()?;
            let litstr = LitStr::new(&ident.to_string(), ident.span());
            Ok(parse_quote!(#litstr))
        } else if input.peek(LitStr) {
            let litstr: LitStr = input.parse()?;
            Ok(parse_quote!(#litstr))
        } else if input.peek(Brace) {
            let block: Block = input.parse()?;
            Ok(parse_quote!(#block))
        } else {
            Err(Error::new(
                input.span(),
                "Pass an identifier, string literal or expression.",
            ))
        }
    }
}

/// Converts an identifier (Ident) or a string literal (LitStr) to a string literal.
pub(crate) struct StaticString;

impl StaticString {
    pub(crate) fn is<const N: usize>(input: ParseStream) -> bool {
        const {
            assert!(N >= 1 && N <= 3);
        }
        match N {
            1 => input.peek(Ident) || input.peek(LitStr),
            2 => input.peek2(Ident) || input.peek2(LitStr),
            3 => input.peek3(Ident) || input.peek3(LitStr),
            _ => unreachable!(),
        }
    }

    pub(crate) fn parse(input: ParseStream) -> Result<LitStr> {
        if input.peek(Ident) {
            let ident: Ident = input.parse()?;
            let litstr = LitStr::new(&ident.to_string(), ident.span());
            Ok(litstr)
        } else if input.peek(LitStr) {
            let litstr = input.parse()?;
            Ok(litstr)
        } else {
            Err(Error::new(input.span(), "Pass a string literal."))
        }
    }
}

/// Convert a string literal (LitStr) or a block (Block) to an expression.
pub(crate) struct BlockExpression;

impl BlockExpression {
    pub(crate) fn is<const N: usize>(input: ParseStream) -> bool {
        const {
            assert!(N >= 1 && N <= 3);
        }
        match N {
            1 => input.peek(Brace) || input.peek(LitStr),
            2 => input.peek2(Brace) || input.peek2(LitStr),
            3 => input.peek3(Brace) || input.peek3(LitStr),
            _ => unreachable!(),
        }
    }

    pub(crate) fn parse(input: ParseStream) -> Result<Expr> {
        if input.peek(LitStr) {
            let litstr: LitStr = input.parse()?;
            Ok(parse_quote!(#litstr))
        } else if input.peek(Brace) {
            let block: Block = input.parse()?;
            Ok(parse_quote!(#block))
        } else {
            Err(Error::new(
                input.span(),
                "Pass a block or a string literal.",
            ))
        }
    }
}

//////////////////////////////////////////////////////////// Tests

#[cfg(test)]
pub(crate) mod tests {
    use proc_macro2::TokenStream;
    use quote::quote;
    use syn::{
        Expr, ExprLit, Lit, Result,
        parse::{ParseStream, Parser},
    };

    use crate::{
        parse_fragment::NodeStack,
        utils::{BlockExpression, DynamicString, StaticString},
    };

    pub(crate) fn test_parser(
        parser: impl Fn(ParseStream, &mut NodeStack) -> Result<TokenStream>,
    ) -> impl Fn(TokenStream) -> Result<TokenStream> {
        move |stream: TokenStream| {
            let closure = |input: ParseStream| {
                let mut nstack = NodeStack::new();
                let res = parser(input.into(), &mut nstack);
                res
            };
            closure.parse2(stream)
        }
    }

    pub(crate) fn runtime_string_to_string(input: ParseStream) -> Result<String> {
        let expr = DynamicString::parse(input)?;
        match expr {
            Expr::Lit(ExprLit {
                lit: Lit::Str(value),
                ..
            }) => Ok(value.value()),
            expr => Ok(quote!(#expr).to_string()),
        }
    }

    ////////// RuntimeString

    #[test]
    fn runtime_parse_ident() {
        let input = quote! { identifier };
        let parsed = runtime_string_to_string.parse2(input).unwrap();
        assert_eq!(parsed, "identifier");
    }

    #[test]
    fn runtime_literal_string() {
        let input = quote! { "literal string" };
        let parsed = runtime_string_to_string.parse2(input).unwrap();
        assert_eq!(parsed, "literal string");
    }

    #[test]
    fn runtime_parse_expression() {
        let input = quote! { {"expression".to_string()} };
        let parsed = runtime_string_to_string.parse2(input).unwrap();
        assert_eq!(parsed, "{ \"expression\" . to_string () }");
    }

    #[test]
    #[should_panic = "identifier, string literal or expression"]
    fn runtime_parse_empty_fail() {
        let input = quote! {};
        let _parsed = runtime_string_to_string.parse2(input).unwrap();
    }

    #[test]
    #[should_panic = "identifier, string literal or expression"]
    fn runtime_parse_unknown_token() {
        let input = quote! {33};
        let _parsed = runtime_string_to_string.parse2(input).unwrap();
    }

    ////////// LiteralString

    #[test]
    fn literal_parse_ident() {
        let input = quote! { identifier };
        let litstr = StaticString::parse.parse2(input).unwrap();
        assert_eq!(litstr.value(), "identifier");
    }

    #[test]
    fn literal_literal_string() {
        let input = quote! { "literal string" };
        let litstr = StaticString::parse.parse2(input).unwrap();
        assert_eq!(litstr.value(), "literal string");
    }

    #[test]
    #[should_panic = "string literal"]
    fn literal_parse_empty_fail() {
        let input = quote! {};
        let _parsed = StaticString::parse.parse2(input).unwrap();
    }

    #[test]
    #[should_panic = "string literal"]
    fn literal_parse_unknown_token() {
        let input = quote! {33};
        let _parsed = StaticString::parse.parse2(input).unwrap();
    }

    ////////// BlockExpression

    #[test]
    fn block_parse_literal() {
        let input = quote! { "test" };
        let expr = BlockExpression::parse.parse2(input).unwrap();
        assert_eq!(quote! { #expr }.to_string(), "\"test\"");
    }

    #[test]
    fn block_parse_block() {
        let input = quote! { { let a = 1; a } };
        let expr = BlockExpression::parse.parse2(input).unwrap();
        assert_eq!(quote! { #expr }.to_string(), "{ let a = 1 ; a }");
    }

    #[test]
    #[should_panic = "block or a string literal"]
    fn block_parse_number() {
        let input = quote! { 12 };
        let _parsed = BlockExpression::parse.parse2(input).unwrap();
    }
}

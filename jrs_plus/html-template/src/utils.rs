use syn::{
    Block, Error, Expr, Ident, LitStr, Result, parse::ParseStream, parse_quote, token::Brace,
};

/// Convert an identifier (Ident), string literal (LitStr) or block (Block) to an expression.
pub(crate) fn parse_runtime_string(input: ParseStream) -> Result<Expr> {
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

/// Converts an identifier (Ident) or a string literal (LitStr) to a string literal.
pub(crate) fn parse_literal_string(input: ParseStream) -> Result<LitStr> {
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

/// Convert a string literal (LitStr) or a block (Block) to an expression.
pub(crate) fn parse_block_expression(input: ParseStream) -> Result<Expr> {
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

//////////////////////////////////////////////////////////// Tests

#[cfg(test)]
mod tests {
    use quote::quote;
    use syn::{
        Expr, ExprLit, Lit, Result,
        parse::{ParseStream, Parser},
    };

    use crate::utils::{parse_block_expression, parse_literal_string, parse_runtime_string};

    pub(crate) fn runtime_string_to_string(input: ParseStream) -> Result<String> {
        let expr = parse_runtime_string(input)?;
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
    fn runtime_parse_literal_string() {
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
        let litstr = parse_literal_string.parse2(input).unwrap();
        assert_eq!(litstr.value(), "identifier");
    }

    #[test]
    fn literal_parse_literal_string() {
        let input = quote! { "literal string" };
        let litstr = parse_literal_string.parse2(input).unwrap();
        assert_eq!(litstr.value(), "literal string");
    }

    #[test]
    #[should_panic = "string literal"]
    fn literal_parse_empty_fail() {
        let input = quote! {};
        let _parsed = parse_literal_string.parse2(input).unwrap();
    }

    #[test]
    #[should_panic = "string literal"]
    fn literal_parse_unknown_token() {
        let input = quote! {33};
        let _parsed = parse_literal_string.parse2(input).unwrap();
    }

    ////////// BlockExpression

    #[test]
    fn block_parse_literal() {
        let input = quote! { "test" };
        let expr = parse_block_expression.parse2(input).unwrap();
        assert_eq!(quote! { #expr }.to_string(), "\"test\"");
    }

    #[test]
    fn block_parse_block() {
        let input = quote! { { let a = 1; a } };
        let expr = parse_block_expression.parse2(input).unwrap();
        assert_eq!(quote! { #expr }.to_string(), "{ let a = 1 ; a }");
    }

    #[test]
    #[should_panic = "block or a string literal"]
    fn block_parse_number() {
        let input = quote! { 12 };
        let _parsed = parse_block_expression.parse2(input).unwrap();
    }
}

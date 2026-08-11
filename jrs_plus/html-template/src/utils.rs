use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::{Error, Expr, Ident, LitStr, Result, parse::ParseStream, token::Brace};

//////////////////////////////////////////////////////////// Runtime strings

pub(crate) enum RuntimeString {
    Static(LitStr),
    Dynamic(Expr),
}

impl RuntimeString {
    pub(crate) fn to_stream_cow_str(&self) -> TokenStream {
        match self {
            RuntimeString::Static(litstr) => LiteralString::to_stream_cow_str(litstr),
            RuntimeString::Dynamic(expr) => quote! {
                ::std::borrow::Cow::<'static, str>::from(#expr)
            },
        }
    }

    pub(crate) fn from_stream(input: ParseStream) -> Result<Self> {
        if input.peek(Ident) {
            let ident: Ident = input.parse()?;
            let litstr = LitStr::new(&ident.to_string(), ident.span());
            Ok(Self::Static(litstr))
        } else if input.peek(LitStr) {
            let litstr = input.parse()?;
            Ok(Self::Static(litstr))
        } else if input.peek(Brace) {
            let expr: Expr = input.parse()?;
            Ok(Self::Dynamic(expr))
        } else if input.is_empty() {
            Err(Error::new(Span::call_site(), "Need to pass a string."))
        } else {
            Err(Error::new(
                input.span(),
                "Unsupported type, this should be an identifier, string literal or expression.",
            ))
        }
    }

    #[cfg(test)]
    fn value(&self) -> String {
        match self {
            RuntimeString::Static(litstr) => litstr.value(),
            RuntimeString::Dynamic(expr) => quote! { #expr }.to_string(),
        }
    }
}

//////////////////////////////////////////////////////////// Literal strings

pub(crate) struct LiteralString;

impl LiteralString {
    pub(crate) fn from_stream(input: ParseStream) -> Result<LitStr> {
        if input.peek(Ident) {
            let ident: Ident = input.parse()?;
            let litstr = LitStr::new(&ident.to_string(), ident.span());
            Ok(litstr)
        } else if input.peek(LitStr) {
            let litstr = input.parse()?;
            Ok(litstr)
        } else if input.is_empty() {
            Err(Error::new(
                Span::call_site(),
                "Need to pass a string literal.",
            ))
        } else {
            Err(Error::new(
                input.span(),
                "Unsupported type, this should be an identifier or a string literal.",
            ))
        }
    }

    pub(crate) fn to_stream_cow_str(litstr: &LitStr) -> TokenStream {
        quote! {
            ::std::borrow::Cow::<'static, str>::from(#litstr)
        }
    }
}

//////////////////////////////////////////////////////////// Tests

#[cfg(test)]
mod tests {
    use quote::quote;
    use syn::parse::Parser;

    use crate::utils::LiteralString;

    use super::RuntimeString;

    #[test]
    fn runtime_parse_ident() {
        let input = quote! { identifier };
        let parsed = RuntimeString::from_stream.parse2(input).unwrap();
        assert_eq!(parsed.value(), "identifier");
    }

    #[test]
    fn runtime_parse_literal_string() {
        let input = quote! { "literal string" };
        let parsed = RuntimeString::from_stream.parse2(input).unwrap();
        assert_eq!(parsed.value(), "literal string");
    }

    #[test]
    fn runtime_parse_expression() {
        let input = quote! { {"expression".to_string()} };
        let parsed = RuntimeString::from_stream.parse2(input).unwrap();
        assert_eq!(parsed.value(), "{ \"expression\" . to_string () }");
    }

    #[test]
    #[should_panic = "pass a string"]
    fn runtime_parse_empty_fail() {
        let input = quote! {};
        let parsed = RuntimeString::from_stream.parse2(input).unwrap();
    }

    #[test]
    #[should_panic = "Unsupported type"]
    fn runtime_parse_unknown_token() {
        let input = quote! {33};
        let parsed = RuntimeString::from_stream.parse2(input).unwrap();
    }

    #[test]
    fn literal_parse_ident() {
        let input = quote! { identifier };
        let litstr = LiteralString::from_stream.parse2(input).unwrap();
        assert_eq!(litstr.value(), "identifier");
    }

    #[test]
    fn literal_parse_literal_string() {
        let input = quote! { "literal string" };
        let litstr = LiteralString::from_stream.parse2(input).unwrap();
        assert_eq!(litstr.value(), "literal string");
    }

    #[test]
    #[should_panic = "pass a string literal"]
    fn literal_parse_empty_fail() {
        let input = quote! {};
        let parsed = LiteralString::from_stream.parse2(input).unwrap();
    }

    #[test]
    #[should_panic = "Unsupported type"]
    fn literal_parse_unknown_token() {
        let input = quote! {33};
        let parsed = LiteralString::from_stream.parse2(input).unwrap();
    }
}

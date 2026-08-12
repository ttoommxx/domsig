use proc_macro::TokenStream;
use syn::parse_macro_input;

mod parse_attribute;
mod parse_content;
mod parse_fragment;
mod parse_node;
mod utils;

use parse_fragment::parse_fragment;

#[proc_macro]
pub fn html(input: TokenStream) -> TokenStream {
    parse_macro_input!(input with parse_fragment).into()
}

use proc_macro::TokenStream;
use syn::parse_macro_input;

mod parse_attribute;
mod parse_content;
mod parse_fragment;
mod parse_node;
mod utils;

use parse_fragment::parse_fragment;

/// Templating macro.
///
/// It supposed nodes with content and without and comments.
///
/// Within the declaration of a node, attribute values are passed by token.
///
/// # Example
/// ```
/// let class = "dark".to_string();
/// let node = html!(<p class = { class }>"some text"</p>);
/// ```
///
/// Within the content of a node, values are also passed by token.
///
/// # Example
/// ```
/// let node = html!("just some text");
/// let parent_node = html!(<div "my-attribute" = { let t = "something"; t } marker style="display: flex">{ node }</div>);
/// ```
///
/// Add a ? at the beginning to parse it as a result (otherwise it will be expected).
#[proc_macro]
pub fn html(input: TokenStream) -> TokenStream {
    parse_macro_input!(input with parse_fragment).into()
}

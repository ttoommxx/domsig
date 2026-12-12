mod generic_impl;
mod lifecycle;
mod promises;
mod refs;
mod signals;
mod style;

#[doc(hidden)]
pub use generic_impl::{ParseAttr, ParseAttrExpr, ParseNode};
pub use lifecycle::ContextProvider;
#[doc(hidden)]
pub use lifecycle::Ctx;
pub use refs::Ref;
pub use style::{Style, style};

pub use html_template::html;

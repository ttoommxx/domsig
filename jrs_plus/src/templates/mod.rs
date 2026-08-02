mod callbacks;
mod component;
mod context_provider;
mod lifecycle;
mod promises;
mod refs;
mod signals;
mod style;
mod template;

pub(crate) use lifecycle::LifeCycleCallback;

pub use component::{Ctx, HtmlLifecycle};
pub use refs::Ref;
pub use style::{Style, style};
pub use template::{ParseAttr, ParseAttrExpr, ParseNode, html, try_html};

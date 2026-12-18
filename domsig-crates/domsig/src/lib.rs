extern crate self as domsig;

pub mod router;
pub mod signals;
pub mod templates;
pub mod utils;

pub use utils::doc;

// re-export web-sys so that it can be used in proc macros and macros
#[doc(hidden)]
pub mod __private {
    pub use web_sys;
}

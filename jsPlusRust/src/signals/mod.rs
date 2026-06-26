mod common;
mod signals_async;
mod signals_sync;

pub use common::{Signal, signal};
pub(crate) use common::{SignalInternal, SignalTrait};
pub(crate) use signals_async::_SignalAsync;
pub(crate) use signals_sync::_SignalSync;

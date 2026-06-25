mod common;
mod signals_async;
mod signals_sync;

pub(crate) use common::{_SignalAsync, _SignalSync, SignalInternal, SignalTrait};
pub use common::{Signal, signal};

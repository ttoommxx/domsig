mod apis;
mod internals;
mod scheduler;
mod signals_async;
mod signals_sync;

pub(crate) use internals::{SignalInternal, SignalTrait, WeakSignal};
pub(crate) use signals_async::_SignalAsync;
pub(crate) use signals_sync::_SignalSync;

pub use apis::{Signal, signal};

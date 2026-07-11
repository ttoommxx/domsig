mod apis;
mod internals;
mod scheduler;
mod signals_async;
mod signals_sync;

pub(crate) use internals::{DynamicSignal, SignalInternal, SignalTrait, WeakSignal};
pub(crate) use scheduler::schedule_signal;
pub(crate) use signals_async::SignalAsync;
pub(crate) use signals_sync::SignalSync;

pub use apis::{Signal, signal};

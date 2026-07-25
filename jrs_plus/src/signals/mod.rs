mod internals;
mod scheduler;
mod signals_async;
mod signals_sync;

pub(crate) use internals::{DynamicSignal, SignalInternal, SignalTrait, WeakSignal};
pub(crate) use signals_async::AsyncSignal;
pub(crate) use signals_sync::SyncSignal;

pub use internals::Signal;
pub use scheduler::Scheduler;
pub use signals_async::async_signal;
pub use signals_sync::signal;

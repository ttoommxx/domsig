mod internals;
mod scheduler;
mod signals;
mod signals_async;
mod signals_sync;

pub(crate) use internals::{DynamicSignal, MaybeFuture, SignalInternal, SignalTrait, WeakSignal};
pub(crate) use scheduler::SchedulerState;
pub(crate) use signals_async::SignalAsync;
pub(crate) use signals_sync::SignalSync;

pub use signals::{Signal, signal};

mod async_signals;
mod internals;
mod scheduler;
mod sync_signals;

pub(crate) use internals::{DynamicSignal, SignalInternal, SignalPropagate, WeakSignal};

pub use async_signals::{AsyncSignal, async_signal};
pub use internals::SignalTrait;
pub use scheduler::Scheduler;
pub use sync_signals::{Signal, signal};

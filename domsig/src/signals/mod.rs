mod async_signals;
mod internals;
mod scheduler;
mod signals;

pub(crate) use internals::{DynamicSignal, SignalInternal, SignalPropagate, WeakSignal};

pub use async_signals::{AsyncSignal, async_signal};
pub use internals::SignalTrait;
pub use scheduler::Scheduler;
pub use signals::{Signal, signal};

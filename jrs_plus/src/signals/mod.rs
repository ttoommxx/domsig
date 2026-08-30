mod internals;
mod scheduler;
mod signals_async;
mod signals_sync;

pub(crate) use internals::{DynamicSignal, SignalInternal, SignalPropagate, WeakSignal};

pub use internals::SignalTrait;
pub use scheduler::Scheduler;
pub use signals_async::{AsyncSignal, async_signal};
pub use signals_sync::{SyncSignal, signal};

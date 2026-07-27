mod internals;
mod scheduler;
mod signals_async;
mod signals_sync;

pub(crate) use internals::{DynamicSignal, SignalInternal};

pub use internals::{Signal, SignalTrait};
pub use scheduler::Scheduler;
pub use signals_async::{TypeAsyncSignal, async_signal};
pub use signals_sync::{TypeSignal, signal};

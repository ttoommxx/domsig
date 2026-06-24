mod common;
mod signals_async;
mod signals_sync;
mod template;

pub(crate) use common::{
    _RootSignalAsync, _RootSignalSync, _SignalAsync, _SignalSync, SignalInternal, SignalTrait,
};
pub use common::{Signal, signal};

mod signals;
mod signals_async;

use std::{cell::RefCell, marker::PhantomData, rc::Rc};

use async_trait::async_trait;

pub use signals_async::Resource;

pub(crate) struct _SignalSync;
pub(crate) struct _SignalAsync;

pub(crate) struct SignalInteral<R, F, _T> {
    callback: F,
    value: R,
    dependencies: Vec<Rc<RefCell<dyn SignalTrait>>>,
    is_queued: bool,
    _type: PhantomData<_T>, // u8 = sync, i8 = async
}

#[async_trait(?Send)]
pub(crate) trait SignalTrait {
    fn run(&mut self);
    async fn run_async(&mut self);
    fn is_queued(&self) -> bool;
    fn set_queue(&mut self, value: bool);
}

pub struct Signal<R, F, _T>(pub(crate) Rc<RefCell<SignalInteral<R, F, _T>>>);

impl<R, F, _T> Clone for Signal<R, F, _T> {
    fn clone(&self) -> Self {
        Signal(self.0.clone())
    }
}

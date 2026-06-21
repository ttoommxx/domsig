mod signals;
mod signals_async;

use std::{
    cell::{Ref, RefCell},
    marker::PhantomData,
    rc::Rc,
};

use async_trait::async_trait;

//////////////////////////////////////////////////////////// Internal structure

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

//////////////////////////////////////////////////////////// Signals and generic implementations

pub struct Signal<R, F, _T>(pub(crate) Rc<RefCell<SignalInteral<R, F, _T>>>);

impl<R, F, _T> Clone for Signal<R, F, _T> {
    fn clone(&self) -> Self {
        Signal(self.0.clone())
    }
}

impl<R, F, _T> Signal<R, F, _T> {
    pub fn get(&self) -> Ref<'_, R> {
        Ref::map(self.0.borrow(), |s| &s.value)
    }

    pub(crate) fn add_dependency(&self, sig: Rc<RefCell<dyn SignalTrait>>) {
        self.0.borrow_mut().dependencies.push(sig);
    }

    pub(crate) fn new(callback: F, value: R) -> Self {
        Self(Rc::new(RefCell::new(SignalInteral {
            value,
            callback,
            dependencies: Vec::new(),
            is_queued: false,
            _type: PhantomData,
        })))
    }
}

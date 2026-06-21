mod signals_async;
mod signals_sync;

use std::{
    cell::{Ref, RefCell},
    marker::PhantomData,
    rc::Rc,
};

use async_trait::async_trait;

//////////////////////////////////////////////////////////// Structures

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

//////////////////////////////////////////////////////////// Generic implementations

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

//////////////////////////////////////////////////////////// Signals macro

#[macro_export]
macro_rules! __specialize_signal {
    (@s $callback:expr $(, $sig:expr)*) => {{
        let callback = move || {
            ($callback)( $( &$sig.get(), )* )
        };
        let value = callback();
        Signal::<_, _, $crate::signals::_SignalSync>::new(callback, value)
    }};
    (@a $callback:expr $(, $sig:expr)*) => {{
        let callback = async move || {
            ($callback)( $( &$sig.get(), )* ).await
        };
        let value = callback().await;
        Signal::<_, _, $crate::signals::_SignalAsync>::new(callback, value)
    }};
    ($($tt:tt)*) => {
        compile_error!("Signal type not recognized, choose between sync(s) or async(a).")
    };
}

#[macro_export]
macro_rules! signal {
    (@$type:ident $callback:expr $(, $sig:expr)*) => {{
        use $crate::signals::{SignalTrait, Signal};
        use std::cell::RefCell;
        use std::rc::Rc;

        // save callbacks to add the signal to parent signals
        let add_deps: [Box<dyn FnOnce(Rc<RefCell<dyn SignalTrait>>)>; _] = [
            $({
                let sig_clone = $sig.clone();
                Box::new(move |s| sig_clone.add_dependency(s))
            },)*
        ];

        // create the signal
        let signal = $crate::__specialize_signal!(@$type $callback $(, $sig)*);

        // register the signal as a dependency
        for add_dependency in add_deps {
            add_dependency(signal.0.clone());
        }

        // return the signal
        signal
    }};
}

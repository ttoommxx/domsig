mod signals_async;
mod signals_sync;
mod signals_template;

use std::{
    cell::{Ref, RefCell},
    marker::PhantomData,
    rc::Rc,
};

use async_trait::async_trait;

//////////////////////////////////////////////////////////// Structures

pub(crate) struct _SignalSync;
pub(crate) struct _RootSignalSync;
pub(crate) struct _SignalAsync;
pub(crate) struct _RootSignalAsync;

pub(crate) struct SignalInteral<R, F, _T> {
    callback: F,
    value: R,
    dependencies: Vec<Rc<RefCell<dyn SignalTrait>>>,
    is_queued: bool,
    _type: PhantomData<_T>,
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
    /// Get the current element
    pub fn get(&self) -> Ref<'_, R> {
        Ref::map(self.0.borrow(), |s| &s.value)
    }

    pub(crate) fn _new(callback: F, value: R) -> Self {
        Self(Rc::new(RefCell::new(SignalInteral {
            value,
            callback,
            dependencies: Vec::new(),
            is_queued: false,
            _type: PhantomData,
        })))
    }

    pub(crate) fn _add_dependency(&self, sig: Rc<RefCell<dyn SignalTrait>>) {
        self.0.borrow_mut().dependencies.push(sig);
    }
}

#[macro_export]
macro_rules! __signal_propagate {
    ($self:ident, $res:ident) => {{
        if $res != $self.value {
            $self.value = $res;
            for dep in &$self.dependencies {
                let mut _dep = dep.borrow_mut();
                // if not queued, move execution to the microqueue
                if !_dep.is_queued() {
                    _dep.set_queue(true);
                    let dep = dep.clone();
                    spawn_local(async move {
                        let mut _dep = dep.borrow_mut();
                        _dep.run_async().await;
                        _dep.set_queue(false);
                    })
                }
            }
        }
    }};
}

//////////////////////////////////////////////////////////// Signals macro

#[macro_export]
macro_rules! __specialize_signal {
    (@s $callback:expr $(, $sig:expr)*) => {{
        let callback = move || {
            ($callback)( $( &$sig.get(), )* )
        };
        let value = callback();
        Signal::<_, _, $crate::signals::_SignalSync>::_new(callback, value)
    }};
    (@a $callback:expr $(, $sig:expr)*) => {{
        let callback = async move || {
            ($callback)( $( &$sig.get(), )* ).await
        };
        let value = callback().await;
        Signal::<_, _, $crate::signals::_SignalAsync>::_new(callback, value)
    }};
    ($($tt:tt)*) => {
        compile_error!("Signal type not recognized, choose between sync(s) or async(a).")
    };
}

#[macro_export]
/// Create a new dependent signal. Each signal starts with
/// @s (sync) or @a (async) followed by a function (sync or async) a list of comma separated signals.
///
/// The function should accept one argument per parent signal, whose type (which has to be specified),
/// is a reference to the type. For example
///
/// # Examples
///
/// ## Sync
/// ```
/// let signal_1 = signal!(@s || 0_u32);
/// let signal_2 = signal!(@s |a: &u32| a+1, signal_1);
/// ```
///
/// ## Async
/// ```
/// let signal_1 = signal!(@a async || 0_u32);
/// let signal_2 = signal!(@s |a: &u32| a+1, signal_1);
/// ```
///
/// Sync and async signals can be combined at will.
macro_rules! signal {
    (@$type:ident $callback:expr $(, $sig:expr)*) => {{
        use $crate::signals::{SignalTrait, Signal};
        use std::cell::RefCell;
        use std::rc::Rc;

        // save callbacks to add the signal to parent signals
        let add_deps: [Box<dyn FnOnce(Rc<RefCell<dyn SignalTrait>>)>; _] = [
            $({
                let sig_clone = $sig.clone();
                Box::new(move |s| sig_clone._add_dependency(s))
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

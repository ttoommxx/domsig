mod signals_async;
mod signals_sync;
mod signals_template;

use std::{
    cell::{Ref, RefCell},
    marker::PhantomData,
    rc::Rc,
};

use async_trait::async_trait;
use web_sys::js_sys::futures::spawn_local;

//////////////////////////////////////////////////////////// Internal structures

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

impl<R, F, _T> SignalInteral<R, F, _T>
where
    R: PartialEq,
{
    /// Propagate a value: when the passed value is different from the produced value, update the signal and run dependencies.
    fn propagate(&mut self, value: R) {
        if value != self.value {
            self.value = value;
            for dep in &self.dependencies {
                let mut _dep = dep.borrow_mut();
                // if not queued, move execution to the microqueue
                if !*_dep.is_queued() {
                    *_dep.is_queued() = true;
                    let dep = dep.clone();
                    spawn_local(async move {
                        let mut _dep = dep.borrow_mut();
                        _dep.run_async().await;
                        *_dep.is_queued() = false;
                    })
                }
            }
        }
    }
}

#[async_trait(?Send)]
pub(crate) trait SignalTrait {
    /// Trigger synchronous execution (if available)
    fn run(&mut self);

    /// Trigger asynchronous execution
    async fn run_async(&mut self);

    /// Proxy for is_queued variable from SignalInternal
    fn is_queued(&mut self) -> &mut bool;
}

//////////////////////////////////////////////////////////// Generic implementations

pub struct Signal<R, F, _T>(pub(crate) Rc<RefCell<SignalInteral<R, F, _T>>>);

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

    pub(crate) fn new(callback: F, value: R) -> Self {
        Self(Rc::new(RefCell::new(SignalInteral {
            value,
            callback,
            dependencies: Vec::new(),
            is_queued: false,
            _type: PhantomData,
        })))
    }

    pub(crate) fn add_dependency(&self, sig: Rc<RefCell<dyn SignalTrait>>) {
        self.0.borrow_mut().dependencies.push(sig);
    }
}

impl<R, F, I> Signal<R, F, (_RootSignalSync, I)>
where
    F: Fn(I) -> R,
    R: PartialEq,
{
    /// Create a new root signals
    pub(crate) fn root(callback: F, init: I) -> Self {
        let value = callback(init);
        Self::new(callback, value)
    }
}

impl<R, F, I> Signal<R, F, (_RootSignalAsync, I)>
where
    F: AsyncFn(I) -> R,
    R: PartialEq,
{
    /// Create a new async root signals
    pub(crate) async fn async_root(callback: F, init: I) -> Self {
        let value = callback(init).await;
        Self::new(callback, value)
    }
}

//////////////////////////////////////////////////////////// Signals macro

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
/// let signal_1 = signal!(@sync || 0_u32);
/// let signal_2 = signal!(@sync |a: &u32| a+1, signal_1);
/// ```
///
/// ## Async
/// ```
/// let signal_1 = signal!(@async async || 0_u32);
/// let signal_2 = signal!(@sync |a: &u32| a+1, signal_1);
/// ```
///
/// Sync and async signals can be combined at will.
#[macro_export]
macro_rules! signal {
    (@root $callback:expr, $init:expr) => {{
        use $crate::signals::Signal;
        Signal::root($callback, $init)
    }};

    (@aroot $callback:expr, $init:expr) => { async {
        use $crate::signals::Signal;
        Signal::async_root($callback, $init).await
    }};

    (@sync $callback:expr $(, $sig:expr)*) => {{
        use $crate::signals::{SignalTrait, Signal};
        use std::{cell::RefCell, rc::Rc};

        // save callbacks to add the signal to parent signals
        let add_deps: [Box<dyn FnOnce(Rc<RefCell<dyn SignalTrait>>)>; _] = [
            $({
                let sig_clone = $sig.clone();
                Box::new(move |s| sig_clone.add_dependency(s))
            },)*
        ];

        // create the signal
        let callback = move || {
            ($callback)( $( &$sig.get(), )* )
        };
        let value = callback();
        let signal = Signal::<_, _, $crate::signals::_SignalSync>::new(callback, value);

        // register the signal as a dependency
        for add_dependency in add_deps {
            add_dependency(signal.0.clone());
        }

        // return the signal
        signal
    }};

    (@async $callback:expr $(, $sig:expr)*) => { async {
        use $crate::signals::{SignalTrait, Signal};
        use std::{cell::RefCell, rc::Rc};

        // save callbacks to add the signal to parent signals
        let add_deps: [Box<dyn FnOnce(Rc<RefCell<dyn SignalTrait>>)>; _] = [
            $({
                let sig_clone = $sig.clone();
                Box::new(move |s| sig_clone.add_dependency(s))
            },)*
        ];

        // create the signal
        let callback = async move || {
            ($callback)( $( &$sig.get(), )* ).await
        };
        let value = callback().await;
        let signal = Signal::<_, _, $crate::signals::_SignalAsync>::new(callback, value);

        // register the signal as a dependency
        for add_dependency in add_deps {
            add_dependency(signal.0.clone());
        }

        // return the signal
        signal
    }};

    ($($tt:tt)*) => {
        compile_error!("Signal type not recognized, choose between sync(s) or async(a).")
    };
}

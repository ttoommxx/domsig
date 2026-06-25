use std::{
    cell::{Ref, RefCell},
    marker::PhantomData,
    rc::Rc,
};

use async_trait::async_trait;
use web_sys::js_sys::futures::spawn_local;

//////////////////////////////////////////////////////////// Internal structures

/// Token to scope synchronous signals.
///
/// (_SignalSync, I) is used for root signals, where I is the type if the input
pub(crate) struct _SignalSync;

/// Token to scope synchronous signals.
///
/// (_SignalAsync, I) is used for root signals, where I is the type if the input
pub(crate) struct _SignalAsync;

pub(crate) struct SignalInternal<R, F, _T> {
    pub(crate) callback: F,
    pub(crate) value: R,
    pub(crate) dependencies: Vec<Rc<RefCell<dyn SignalTrait<()>>>>,
    pub(crate) is_queued: bool,
    pub(crate) _type: PhantomData<_T>,
}

impl<R, F, _T> SignalInternal<R, F, _T>
where
    R: PartialEq,
{
    /// Propagate a value: when the passed value is different from the produced value, update the signal and run dependencies.
    pub(crate) fn propagate(&mut self, value: R) {
        if value != self.value {
            self.value = value;
            for dep in &self.dependencies {
                let mut _dep = dep.borrow_mut();
                // if not queued, move execution to the microqueue
                if !_dep.is_queued() {
                    _dep.set_queue(true);
                    let dep = dep.clone();
                    spawn_local(async move {
                        let mut _dep = dep.borrow_mut();
                        _dep.schedule_async(()).await;
                        _dep.set_queue(false);
                    })
                }
            }
        }
    }
}

#[async_trait(?Send)]
pub(crate) trait SignalTrait<I> {
    /// Trigger synchronous execution (if available)
    fn schedule_sync(&mut self, input: I);

    /// Trigger asynchronous execution
    async fn schedule_async(&mut self, input: I);

    /// Returned if the signal is queued
    fn is_queued(&self) -> bool;

    /// Set queue status of the signals
    fn set_queue(&mut self, value: bool);
}

//////////////////////////////////////////////////////////// Generic implementations

pub struct Signal<R, F, _T>(pub(crate) Rc<RefCell<SignalInternal<R, F, _T>>>);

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

    /// Create a new element wrapper
    pub(crate) fn new(callback: F, value: R) -> Self {
        Self(Rc::new(RefCell::new(SignalInternal {
            value,
            callback,
            dependencies: Vec::new(),
            is_queued: false,
            _type: PhantomData,
        })))
    }

    /// Add dependency to the current signal
    pub(crate) fn add_dependency(&self, sig: Rc<RefCell<dyn SignalTrait<()>>>) {
        self.0.borrow_mut().dependencies.push(sig);
    }
}

// this only apply to derived signals
impl<R, F, _T> Signal<R, F, _T>
where
    SignalInternal<R, F, _T>: SignalTrait<()>,
    R: 'static,
    F: 'static,
    _T: 'static,
{
    /// Register derived signal to dependencies
    pub(crate) fn add_as_dependency<const N: usize>(
        &self,
        parents: [Box<dyn FnOnce(Rc<RefCell<dyn SignalTrait<()>>>)>; N],
    ) {
        for add_dep in parents {
            add_dep(self.0.clone());
        }
    }
}

//////////////////////////////////////////////////////////// Signals macro

#[macro_export]
macro_rules! __collect_parents_signals {
    ($($sig:expr),*) => {{
        let add_deps: [Box<dyn FnOnce(Rc<RefCell<dyn SignalTrait<()>>>)>; _] = [
            $({
                let sig_clone = $sig.clone();
                Box::new(move |s| sig_clone.add_dependency(s))
            },)*
        ];
        add_deps
    }};
}

/// Create a new dependent signal. Each signal starts with
/// @sync, @async, @root or @aroot followed by a function a list of comma separated signals.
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
macro_rules! __signal {
    (@root $callback:expr, $init:expr) => {{
        use $crate::signals::Signal;
        Signal::sync_new($callback, $init)
    }};

    (@aroot $callback:expr, $init:expr) => { async {
        use $crate::signals::Signal;
        Signal::async_new($callback, $init).await
    }};

    (@sync $callback:expr $(, $sig:expr)*) => {{
        use $crate::signals::{SignalTrait, Signal};
        use std::{cell::RefCell, rc::Rc};

        let add_deps = $crate::__collect_parents_signals!($($sig),*);

        // create the signal
        let callback = move |_: ()| ($callback)( $( &$sig.get(), )* );
        let signal = Signal::sync_new(callback, ());

        signal.add_as_dependency(add_deps);

        // return the signal
        signal
    }};

    (@async $callback:expr $(, $sig:expr)*) => { async {
        use $crate::signals::{SignalTrait, Signal};
        use std::{cell::RefCell, rc::Rc};

        let add_deps = $crate::__collect_parents_signals!($($sig),*);

        // create the signal
        let callback = async move |_: ()| ($callback)( $( &$sig.get(), )* ).await;
        let signal = Signal::async_new(callback, ()).await;

        signal.add_as_dependency(add_deps);

        // return the signal
        signal
    }};

    ($($tt:tt)*) => {
        compile_error!("Signal type not recognized, choose between sync(s) or async(a).")
    };
}

pub use __signal as signal;

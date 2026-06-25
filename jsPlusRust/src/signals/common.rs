use std::{
    any::Any,
    cell::{Ref, RefCell},
    marker::PhantomData,
    rc::{Rc, Weak},
};

use async_trait::async_trait;
use wasm_bindgen::{JsValue, prelude::wasm_bindgen};
use web_sys::js_sys::futures::spawn_local;

//////////////////////////////////////////////////////////// Internal structures

/// Token to scope synchronous signals. I=() is a derived signal.
pub(crate) struct _SignalSync<I>(I);

/// Token to scope synchronous signals. I=() is a derived signal.
pub(crate) struct _SignalAsync<I>(I);

pub(crate) struct SignalInternal<R, F, _T> {
    pub(crate) callback: F,
    pub(crate) value: R,
    pub(crate) dependencies: Vec<Weak<RefCell<dyn SignalTrait<()>>>>,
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
            self.dependencies.retain(|dep| {
                if let Some(dep) = dep.upgrade() {
                    // if not queued, move execution to the microqueue
                    let is_free = dep
                        .try_borrow_mut() // try borrow is important because it could be currently borrowed
                        .map(|mut d| d.try_queue())
                        .unwrap_or(false);
                    if is_free {
                        spawn_local(async move {
                            let mut _dep = dep.borrow_mut();
                            _dep.schedule_async(()).await;
                            _dep.set_free();
                        })
                    }
                    true
                } else {
                    false
                }
            });
        }
    }
}

#[async_trait(?Send)]
pub(crate) trait SignalTrait<I> {
    /// Trigger synchronous execution (if available)
    fn schedule_sync(&mut self, input: I);

    /// Trigger asynchronous execution
    async fn schedule_async(&mut self, input: I);

    /// Try queueing the signal
    fn try_queue(&mut self) -> bool;

    /// Set queue status to free
    fn set_free(&mut self);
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
    pub(crate) fn add_dependency(&self, sig: Weak<RefCell<dyn SignalTrait<()>>>) {
        self.0.borrow_mut().dependencies.push(sig);
    }
}

impl<R, F, _T> Into<JsValue> for Signal<R, F, _T>
where
    F: 'static,
    R: 'static,
    _T: 'static,
{
    fn into(self) -> JsValue {
        #[wasm_bindgen]
        struct Wrapper(Rc<dyn Any>);

        Wrapper(self.0.clone()).into()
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
    /// Register derived signal to parents (the derived signal is always of type I=())
    pub(crate) fn add_as_dependency<const N: usize>(
        &self,
        parents: [Box<dyn FnOnce(Weak<RefCell<dyn SignalTrait<()>>>)>; N],
    ) {
        let dyn_self: Rc<RefCell<dyn SignalTrait<()>>> = self.0.clone();
        for add_dep in parents {
            add_dep(Rc::downgrade(&dyn_self));
        }
    }
}

//////////////////////////////////////////////////////////// Signals macro

#[macro_export]
macro_rules! __parent_signal_callbacks {
    ($($sig:expr),*) => {{
        let add_deps: [Box<dyn FnOnce(Weak<RefCell<dyn SignalTrait<()>>>)>; _] = [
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
        use std::{cell::RefCell, rc::Weak};

        let add_deps = $crate::__parent_signal_callbacks!($($sig),*);

        // create the signal
        let callback = move |_: ()| ($callback)( $( &$sig.get(), )* );
        let signal = Signal::sync_new(callback, ());

        signal.add_as_dependency(add_deps);

        // return the signal
        signal
    }};

    (@async $callback:expr $(, $sig:expr)*) => { async {
        use $crate::signals::{SignalTrait, Signal};
        use std::{cell::RefCell, rc::Weak};

        let add_deps = $crate::__parent_signal_callbacks!($($sig),*);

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

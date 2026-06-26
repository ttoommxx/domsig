use std::{
    cell::{Ref, RefCell},
    marker::PhantomData,
    rc::{Rc, Weak},
};

use crate::signals::{SignalInternal, SignalTrait};

//////////////////////////////////////////////////////////// Types

pub(crate) struct StrongSignal<S: ?Sized>(pub(crate) Rc<RefCell<S>>);

pub type Signal<R, F, _T> = StrongSignal<SignalInternal<R, F, _T>>;

pub(crate) struct WeakSignal<S: ?Sized>(pub(crate) Weak<RefCell<S>>);

pub(crate) type Wignal = WeakSignal<dyn SignalTrait<()>>;

//////////////////////////////////////////////////////////// Implementations

impl<S> Clone for StrongSignal<S> {
    fn clone(&self) -> Self {
        StrongSignal(self.0.clone())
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
    pub(crate) fn add_dependency(&self, sig: Wignal) {
        self.0.borrow_mut().dependencies.push(sig);
    }
}

// this only apply to derived signals
impl<S> StrongSignal<S>
where
    S: SignalTrait<()> + 'static,
{
    /// Register derived signal to parents (the derived signal is always of type I=())
    pub(crate) fn add_as_dependency<const N: usize>(&self, parents: [Box<dyn FnOnce(Wignal)>; N]) {
        for add_dep in parents {
            add_dep(self.into_weak_signal());
        }
    }

    /// Turn the signal into a weak signal
    pub(crate) fn into_weak_signal(&self) -> Wignal {
        let self_weak = Rc::downgrade(&self.0);
        let self_dyn: Weak<RefCell<dyn SignalTrait<()>>> = self_weak;
        WeakSignal(self_dyn)
    }
}

//////////////////////////////////////////////////////////// Macro

#[macro_export]
macro_rules! __parent_signal_callbacks {
    ($($sig:expr),*) => {{
        use $crate::signals::Wignal;

        let add_deps: [Box<dyn FnOnce(Wignal)>; _] = [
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
        use $crate::signals::Signal;

        let add_deps = $crate::__parent_signal_callbacks!($($sig),*);

        // create the signal
        let callback = move |_: ()| ($callback)( $( &$sig.get(), )* );
        let signal = Signal::sync_new(callback, ());

        signal.add_as_dependency(add_deps);

        // return the signal
        signal
    }};

    (@async $callback:expr $(, $sig:expr)*) => { async {
        use $crate::signals::Signal;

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

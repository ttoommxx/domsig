use std::{
    cell::{Cell, RefCell},
    marker::PhantomData,
    rc::Rc,
};

use crate::signals::{SignalInternal, SignalTrait, WeakSignal};

pub struct Signal<R, F, _T>(pub(crate) Rc<SignalInternal<R, F, _T>>);

impl<R, F, _T> Clone for Signal<R, F, _T> {
    fn clone(&self) -> Self {
        Signal(self.0.clone())
    }
}

impl<R, F, _T> Signal<R, F, _T> {
    /// Get the current element
    #[inline]
    pub fn get(&self) -> Rc<R> {
        self.0.result.borrow().clone()
    }

    /// Create a new element wrapper
    pub(crate) fn new(callback: F, input: R) -> Self {
        Self(Rc::new(SignalInternal {
            callback,
            result: RefCell::new(Rc::new(input)),
            dependencies: RefCell::new(Vec::new()),
            is_queued: Cell::new(false),
            runs: Cell::new(0),
            _type: PhantomData,
        }))
    }

    /// Turn the signal in a callback that adds to its dependencies
    pub(crate) fn into_callback_add_dependencies(self) -> Box<impl FnOnce(WeakSignal)> {
        Box::new(move |s| self.0.dependencies.borrow_mut().push(s))
    }

    /// Register derived signal to parents (the derived signal is always of type I=())
    pub(crate) fn add_as_dependency<const N: usize>(
        &self,
        parents: [Box<dyn FnOnce(WeakSignal)>; N],
    ) where
        SignalInternal<R, F, _T>: SignalTrait,
        F: 'static,
        R: 'static,
        _T: 'static,
    {
        let self_weak = Rc::downgrade(&self.0);
        for add_dep in parents {
            add_dep(self_weak.clone());
        }
    }
}

//////////////////////////////////////////////////////////// Macro

/// Create a new dependent signal. Each signal starts with
/// - optional {@async} if the provided function needs to be awaited, followed by either:
/// - {function}, {signal1}, {signal2}, ... (derived signals)
/// - {initial value} => {function} (root signals)
///
/// The function should accept one argument per parent signal, whose type (which has to be specified),
/// is a reference to the type. For example
///
/// # Examples
///
/// ## Sync
/// ```
/// let signal_1 = signal!(|| 0_u32);
/// let signal_2 = signal!(|a: &u32| a+1, signal_1);
/// let signal_3 = signal!(1_i32 => |j| j*2);
/// ```
///
/// ## Async
/// ```
/// async {
///     let signal_1 = signal!(async || 1_u32).await;
///     let signal_2 = signal!(@async "tommaso_n" => async |s| s.to_string()).await;
///     let signal_3 = signal!(@async |n: u32, name: String| format!("{name}_{n}"), signal_1, signal_2);
/// }
/// ```
///
/// Sync and async signals can be combined at will.
///
/// Synchronous signals will receive a reference to the parent value.
///
/// Asynchronous signals will receive a clone of the parent value.
/// If this is expensive, it is recommended to wrap via Rc.
///
/// Signals are very aggressively dropped by the compiler as they are 'static, so it is always recommended to
/// tie them to the lifetime of another object if they don't have children.
/// The framework takes care of this when using them within `html`, otherwise it is recommended to use `Ctx::register_value`.
#[macro_export]
macro_rules! __signal {
    ($input:expr => $callback:expr) => {
        $crate::signals::Signal::sync_new($callback, $input)
    };

    (@async $input:expr => $callback:expr) => {
        $crate::signals::Signal::async_new($callback, $input)
    };

    ($callback:expr $(, $sig:expr)*) => {{
        use $crate::signals::{Signal, WeakSignal};

        let add_deps: [Box<dyn FnOnce(WeakSignal)>; _] = [
            $( $sig.clone().into_callback_add_dependencies() ,)*
        ];

        let callback = move |_: ()| ($callback)( $( &*$sig.get(), )* );
        let signal = Signal::sync_new(callback, ());

        signal.add_as_dependency(add_deps);

        signal
    }};

    (@async $callback:expr $(, $sig:expr)*) => { async {
        use $crate::signals::{Signal, WeakSignal};

        let add_deps: [Box<dyn FnOnce(WeakSignal)>; _] = [
            $( $sig.clone().into_callback_add_dependencies() ,)*
        ];

        let callback = async move |_: ()| ($callback)( $( &*$sig.get(), )* ).await;
        let signal = Signal::async_new(callback, ()).await;

        signal.add_as_dependency(add_deps);

        signal
    }};

    ($($tt:tt)*) => {
        compile_error!("Signal type not recognized, choose between sync and async.")
    };
}

pub use __signal as signal;

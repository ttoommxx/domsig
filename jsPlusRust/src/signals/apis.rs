use std::{
    cell::{Ref, RefCell},
    marker::PhantomData,
    rc::{Rc, Weak},
};

use crate::signals::{SignalInternal, SignalTrait, WeakSignal};

pub(crate) struct BaseSignal<S: ?Sized>(pub(crate) Rc<RefCell<S>>);

pub type Signal<R, F, _T> = BaseSignal<SignalInternal<R, F, _T>>;

impl<S> Clone for BaseSignal<S> {
    fn clone(&self) -> Self {
        BaseSignal(self.0.clone())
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

    /// Turn the signal in a callback that adds to its dependencies
    pub(crate) fn into_callback_add_dependencies(self) -> Box<impl FnOnce(WeakSignal)> {
        Box::new(move |s| self.0.borrow_mut().dependencies.push(s))
    }
}

// this only apply to derived signals
impl<S> BaseSignal<S>
where
    S: SignalTrait<()> + 'static,
{
    /// Register derived signal to parents (the derived signal is always of type I=())
    pub(crate) fn add_as_dependency<const N: usize>(
        &self,
        parents: [Box<dyn FnOnce(WeakSignal)>; N],
    ) {
        for add_dep in parents {
            add_dep(self.into_weak_signal());
        }
    }

    /// Turn the signal into a weak signal
    pub(crate) fn into_weak_signal(&self) -> WeakSignal {
        let self_weak = Rc::downgrade(&self.0);
        let self_dyn: Weak<RefCell<dyn SignalTrait<()>>> = self_weak;
        WeakSignal(self_dyn)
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
///     let signal_1 = signal!(@async async || 1_u32).await;
///     let signal_2 = signal!(@async "tommaso_n" => async |s| s.to_string()).await;
///     let signal_3 = signal!(|n: &u32, name: &String| format!("{name}_{n}"), signal_1, signal_2);
/// }
/// ```
///
/// Sync and async signals can be combined at will.
#[macro_export]
macro_rules! __signal {
    ($init:expr => $callback:expr) => {{
        use $crate::signals::Signal;

        Signal::sync_new($callback, $init)
    }};

    (@async $init:expr => $callback:expr) => { async {
        use $crate::signals::Signal;

        Signal::async_new($callback, $init).await
    }};

    ($callback:expr $(, $sig:expr)*) => {{
        use $crate::signals::{Signal, WeakSignal};

        let add_deps: [Box<dyn FnOnce(WeakSignal)>; _] = [
            $( $sig.clone().into_callback_add_dependencies() ,)*
        ];

        let callback = move |_: ()| ($callback)( $( &$sig.get(), )* );
        let signal = Signal::sync_new(callback, ());

        signal.add_as_dependency(add_deps);

        signal
    }};

    (@async $callback:expr $(, $sig:expr)*) => { async {
        use $crate::signals::{Signal, WeakSignal};

        let add_deps: [Box<dyn FnOnce(WeakSignal)>; _] = [
            $( $sig.clone().into_callback_add_dependencies() ,)*
        ];

        let callback = async move |_: ()| ($callback)( $( &$sig.get(), )* ).await;
        let signal = Signal::async_new(callback, ()).await;

        signal.add_as_dependency(add_deps);

        signal
    }};

    ($($tt:tt)*) => {
        compile_error!("Signal type not recognized, choose between sync and async.")
    };
}

pub use __signal as signal;

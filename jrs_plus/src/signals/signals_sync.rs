use std::{cell::Cell, marker::PhantomData, rc::Rc};

use crate::signals::{Scheduler, SignalInternal, SignalPropagate, SignalTrait, WeakSignal};

//////////////////////////////////////////////////////////// Sync signal type attributes

#[must_use = "Signals must be stored as values to remain active, for example pass them to `html!`."]
pub struct SyncSignal<I, F, R>(pub(crate) Rc<_SyncSignal<I, F, R>>);

impl<I, F, R> Clone for SyncSignal<I, F, R> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

pub(crate) struct _SyncSignal<I, F, R> {
    is_queued: Cell<bool>,
    _input_marker: PhantomData<I>,
    callback: F,
    internal: SignalInternal<R>,
}

impl<F, R> SignalPropagate for _SyncSignal<(), F, R>
where
    F: Fn(()) -> R + 'static,
    R: PartialEq + 'static,
{
    fn execute(self: Rc<Self>, sched: &Scheduler) {
        self.is_queued.set(false);
        let res = (self.callback)(());
        self.internal.propagate(res, sched);
    }

    fn try_queue(self: Rc<Self>, sched: &Scheduler) {
        if !self.is_queued.get() {
            self.is_queued.set(true);
            sched.push_signal(self);
        }
    }
}

impl<I, F, R> SignalTrait for SyncSignal<I, F, R>
where
    I: 'static,
    F: Fn(I) -> R + 'static,
    R: 'static,
{
    type Result = R;

    #[inline]
    fn get(&self) -> Rc<R> {
        self.0.internal.result.borrow().clone()
    }

    #[doc(hidden)]
    fn to_callback_add_dependencies(&self) -> Box<dyn FnOnce(WeakSignal)> {
        let this_signal = self.clone().to_owned();
        Box::new(move |s| this_signal.0.internal.dependencies.borrow_mut().push(s))
    }
}

//////////////////////////////////////////////////////////// Signal type APIs

/// Implementation for root signals
impl<I, F, R> SyncSignal<I, F, R>
where
    F: Fn(I) -> R + 'static,
    R: PartialEq + 'static,
    I: 'static,
{
    pub fn new(callback: F, init: I) -> Self {
        let result = callback(init);
        Self(Rc::new(_SyncSignal {
            _input_marker: PhantomData,
            is_queued: Cell::new(false),
            callback,
            internal: SignalInternal::new(result),
        }))
    }

    /// Run the signal with the current inputs concurrenctly with other signals
    pub fn schedule(&self, input: I, sched: &Scheduler) {
        let res = (self.0.callback)(input);
        self.0.internal.propagate(res, sched);
    }

    /// Run the signal with the current inputs
    pub fn run(&self, input: I) {
        Scheduler::run(|sched| self.schedule(input, sched));
    }

    /// Return currently held value
    #[inline]
    pub fn get(&self) -> Rc<R> {
        self.0.internal.result.borrow().clone()
    }

    /// Turn the signal in a callback that adds to its dependencies
    #[doc(hidden)]
    pub fn to_callback_add_dependencies(&self) -> Box<dyn FnOnce(WeakSignal)> {
        let this_signal = self.clone().to_owned();
        Box::new(move |s| this_signal.0.internal.dependencies.borrow_mut().push(s))
    }
}

/// Implementation for derived signals
impl<F, R> SyncSignal<(), F, R>
where
    F: Fn(()) -> R + 'static,
    R: PartialEq + 'static,
{
    /// Trigger the signal concurrenctly with other signals
    pub fn schedule_trigger(&self, sched: &Scheduler) {
        self.schedule((), sched);
    }

    /// Trigger the signal
    pub fn trigger(&self) {
        self.run(())
    }

    #[doc(hidden)]
    pub fn add_parents<const N: usize>(&self, parents: [Box<dyn FnOnce(WeakSignal)>; N]) {
        for parent in parents {
            parent(Rc::downgrade(&self.0) as WeakSignal);
        }
    }
}

//////////////////////////////////////////////////////////// Macro

/// Create a new signal. Each signal starts with
/// - {function}, {signal1}, {signal2}, ... (derived signals)
/// - {initial value} => {function} (root signals)
///
/// The function should accept one argument per parent signal, whose type (which has to be specified),
/// is a reference to the type. For example
///
/// # Examples
///
/// ```
/// let signal_1 = signal!(|| 0_u32);
/// let signal_2 = signal!(|a: &u32| a+1, signal_1);
/// let signal_3 = signal!(1_i32 => |j| j*2);
/// let signal_4 = signal!(|a: &u32, b: &i32| *a as i32 - b, signal_2, signal_3);
/// ```
///
/// Sync and async signals can be combined at will.
///
/// Signals are very aggressively dropped by the compiler as they are 'static, so it is always recommended to
/// tie them to the lifetime of another object if they don't have children.
/// The framework takes care of this when using them within `html!`,
/// otherwise it is recommended to use `Ctx::register_value`.
#[doc(hidden)]
#[macro_export]
macro_rules! __signal {
    ($input:expr => $callback:expr) => {
        $crate::signals::SyncSignal::new($callback, $input)
    };

    ($callback:expr $(, $sig:ident)*) => {{
        #[allow(unused_imports)]
        use $crate::signals::{SyncSignal, SignalTrait};

        $( let $sig = ::std::clone::Clone::clone(&$sig); )*
        let parents = [ $( SignalTrait::to_callback_add_dependencies(&$sig) ,)* ];

        let callback = move |_: ()| ($callback)( $( SignalTrait::get(&$sig).as_ref(), )* );
        let signal = SyncSignal::new(callback, ());

        SyncSignal::add_parents(&signal, parents);

        signal
    }};
}

pub use __signal as signal;

//////////////////////////////////////////////////////////// Tests

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, ops::AddAssign, rc::Rc};

    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

    use crate::signals::signal;

    wasm_bindgen_test_configure!(run_in_browser);

    // CREATE

    #[wasm_bindgen_test]
    fn dependency_simple() {
        let sig_root = signal!(0 => |t: u32| t + 1);
        let sig_depth1 = signal!(|t: &u32| t + 1, sig_root);
        let sig_depth2 = signal!(|t: &u32| t + 1, sig_depth1);

        assert_eq!(*sig_depth2.get(), 3);
    }

    // remember, for more than 1 variable we batch in microqueue!
    #[wasm_bindgen_test]
    fn dependency_diamond() {
        let sig_root = signal!(|| 1_u32);
        let sig_1 = signal!(|t: &u32| t + 1, sig_root);
        let sig_2 = signal!(|t: &u32| t + 3, sig_root);
        let sig_leaf = signal!(|t1: &u32, t2: &u32| t1 + t2, sig_1, sig_2);

        assert_eq!(*sig_leaf.get(), 6);
    }

    // DEPENDENCY

    #[wasm_bindgen_test]
    async fn self_dependency() {
        let mut v = 0;
        let signal = signal!(v => |c| c + 1);
        v += 2;
        signal.run(v);

        assert_eq!(*signal.get(), 3);
    }

    #[wasm_bindgen_test]
    async fn dependency_multi_no_change() {
        let sig_root = signal!(|| 1);
        let sig_der_1 = signal!(|c: &i32| *c, sig_root);
        let sig_der_2 = signal!(|c: &i32| { -*c }, sig_root);
        let _sig_leaf = signal!(|c1: &i32, c2: &i32| { *c1 + *c2 }, sig_der_1, sig_der_2);
        let runs = Rc::new(RefCell::new(0));
        let _runs = runs.clone();

        let _sig_end = signal!(
            |_c1, _c2| _runs.borrow_mut().add_assign(1),
            sig_der_1,
            sig_der_2
        );
        sig_root.trigger();

        assert_eq!(*runs.borrow(), 1);
    }
}

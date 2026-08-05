use std::{cell::Cell, rc::Rc};

use crate::signals::{Scheduler, Signal, SignalInternal, SignalTrait};

//////////////////////////////////////////////////////////// Sync signal type attributes

pub struct TypeSignal {
    is_queued: Cell<bool>,
}

impl TypeSignal {
    fn new() -> Self {
        Self {
            is_queued: Cell::new(false),
        }
    }
}

//////////////////////////////////////////////////////////// Internal structure implementation

impl<F, R> SignalTrait for SignalInternal<(), F, R, TypeSignal>
where
    F: Fn(()) -> R + 'static,
    R: PartialEq + 'static,
{
    fn execute(self: Rc<Self>, sched: &Scheduler) {
        self.type_attr.is_queued.set(false);
        let res = (self.callback)(());
        self.propagate(res, sched);
    }

    fn try_queue(self: Rc<Self>, sched: &Scheduler) {
        if !self.type_attr.is_queued.get() {
            self.type_attr.is_queued.set(true);
            sched.push_signal(self);
        }
    }
}

//////////////////////////////////////////////////////////// Signal type APIs

/// Implementation for root signals
impl<I, F, R> Signal<I, F, R, TypeSignal>
where
    F: Fn(I) -> R,
    R: PartialEq,
{
    /// Run the signal with the current inputs concurrenctly with other signals
    pub fn schedule(&self, input: I, sched: &Scheduler) {
        let res = (self.0.callback)(input);
        self.0.propagate(res, sched);
    }

    /// Run the signal with the current inputs
    pub fn run(&self, input: I) {
        Scheduler::run(|sched| self.schedule(input, sched));
    }

    /// Create a new signal
    pub fn sync_new(callback: F, input: I) -> Self {
        let value = callback(input);
        Self::new(callback, value, TypeSignal::new())
    }
}

/// Implementation for derived signals
impl<F, R> Signal<(), F, R, TypeSignal>
where
    F: Fn(()) -> R,
    R: PartialEq,
{
    /// Trigger the signal concurrenctly with other signals
    pub fn schedule_trigger(&self, sched: &Scheduler) {
        self.schedule((), sched);
    }

    /// Trigger the signal
    pub fn trigger(&self) {
        self.run(())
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
        $crate::signals::Signal::sync_new($callback, $input)
    };

    ($callback:expr $(, $sig:ident)*) => {{
        use $crate::signals::{Signal};

        $( let $sig = $sig.clone(); )*
        let parents = [ $( $sig.clone().into_callback_add_dependencies() ,)* ];

        let callback = move |_: ()| ($callback)( $( $sig.get().as_ref(), )* );
        let signal = Signal::sync_new(callback, ());

        signal.add_parents(parents);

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

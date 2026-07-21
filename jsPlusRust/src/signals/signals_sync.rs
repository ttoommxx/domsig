use std::{cell::Cell, rc::Rc};

use crate::signals::{Scheduler, Signal, SignalInternal, SignalTrait};

//////////////////////////////////////////////////////////// Sync signal type attributes

pub(crate) struct SyncSignal {
    is_queued: Cell<bool>,
}

impl SyncSignal {
    fn new() -> Self {
        Self {
            is_queued: Cell::new(false),
        }
    }
}

//////////////////////////////////////////////////////////// Internal structure implementation

impl<F, R> SignalTrait for SignalInternal<(), F, R, SyncSignal>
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
impl<I, F, R> Signal<I, F, R, SyncSignal>
where
    F: Fn(I) -> R,
    R: PartialEq,
{
    /// Run the signal with the current inputs
    pub fn run(&self, input: I, sched: &Scheduler) {
        let res = (self.0.callback)(input);
        self.0.propagate(res, sched);
    }

    /// Create a new signal
    pub(crate) fn sync_new(callback: F, input: I) -> Self {
        let value = callback(input);
        Self::new(callback, value, SyncSignal::new())
    }
}

/// Implementation for derived signals
impl<F, R> Signal<(), F, R, SyncSignal>
where
    F: Fn(()) -> R,
    R: PartialEq,
{
    /// Trigger the signal
    pub fn trigger(&self, sched: &Scheduler) {
        self.run((), sched);
    }
}

//////////////////////////////////////////////////////////// Macro

/// Create a new signal. Each signal starts with
/// - optional {@async} if the provided function needs to be awaited, followed by either:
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
/// ```
///
/// Sync and async signals can be combined at will.
///
/// Signals are very aggressively dropped by the compiler as they are 'static, so it is always recommended to
/// tie them to the lifetime of another object if they don't have children.
/// The framework takes care of this when using them within `html`, otherwise it is recommended to use `Ctx::register_value`.
#[macro_export]
macro_rules! __signal {
    ($input:expr => $callback:expr) => {
        $crate::signals::Signal::sync_new($callback, $input)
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
}

pub use __signal as signal;

//////////////////////////////////////////////////////////// Tests

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, ops::AddAssign, rc::Rc};

    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

    use crate::signals::{Scheduler, signal};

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
        let _sig_root = sig_root.clone();
        let sig_1 = signal!(|t: &u32| t + 1, sig_root);
        let sig_2 = signal!(|t: &u32| t + 3, _sig_root);
        let sig_leaf = signal!(|t1: &u32, t2: &u32| t1 + t2, sig_1, sig_2);

        assert_eq!(*sig_leaf.get(), 6);
    }

    // DEPENDENCY

    #[wasm_bindgen_test]
    async fn self_dependency() {
        let mut v = 0;
        let signal = signal!(v => |c| c + 1);
        v += 2;
        Scheduler::run(|sched| signal.run(v, sched));

        assert_eq!(*signal.get(), 3);
    }

    #[wasm_bindgen_test]
    async fn dependency_multi_no_change() {
        let sig_root = signal!(|| 1);

        let sig_root_clone = sig_root.clone();
        let sig_der_1 = signal!(|c: &i32| *c, sig_root_clone);

        let sig_root_clone2 = sig_root.clone();
        let sig_der_2 = signal!(|c: &i32| { -*c }, sig_root_clone2);

        let sig_der_1_clone = sig_der_1.clone();
        let sig_der_2_clone = sig_der_2.clone();
        let _sig_leaf = signal!(
            |c1: &i32, c2: &i32| { *c1 + *c2 },
            sig_der_1_clone,
            sig_der_2_clone
        );
        let runs = Rc::new(RefCell::new(0));
        let _runs = runs.clone();

        let _sig_end = signal!(
            |_c1, _c2| _runs.borrow_mut().add_assign(1),
            sig_der_1,
            sig_der_2
        );
        Scheduler::run(|sched| sig_root.trigger(sched));

        assert_eq!(*runs.borrow(), 1);
    }
}

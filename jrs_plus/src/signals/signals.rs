use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use crate::signals::{Scheduler, SignalInternal, SignalPropagate, SignalTrait, WeakSignal};

//////////////////////////////////////////////////////////// Sync signal type attributes

#[must_use = "Signals must be stored as values to remain active, for example pass them to `html!`."]
pub struct Signal<R, I = ()>(pub(crate) Rc<_Signal<R, I>>)
where
    R: 'static,
    I: 'static;

pub(crate) struct _Signal<R, I>
where
    R: 'static,
    I: 'static,
{
    is_queued: Cell<bool>,
    callback: Box<dyn Fn(I) -> R>,
    internal: RefCell<SignalInternal<R>>,
}

impl<R, I> Clone for Signal<R, I> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<R> SignalPropagate for _Signal<R, ()>
where
    R: PartialEq,
{
    fn execute(self: Rc<Self>, sched: &Scheduler) {
        self.is_queued.set(false);
        let res = (self.callback)(());
        self.internal.borrow_mut().propagate(res, sched);
    }

    fn try_queue(self: Rc<Self>, sched: &Scheduler) {
        if !self.is_queued.get() {
            self.is_queued.set(true);
            sched.push_signal(self);
        }
    }
}

impl<R, I> SignalTrait for Signal<R, I> {
    type Result = R;

    #[inline]
    fn get(&self) -> Rc<R> {
        self.0.internal.borrow().result.clone()
    }

    #[doc(hidden)]
    fn to_callback_add_dependencies(&self) -> Box<dyn FnOnce(WeakSignal)> {
        let this_signal = self.to_owned();
        Box::new(move |s| this_signal.0.internal.borrow_mut().dependencies.push(s))
    }
}

//////////////////////////////////////////////////////////// Signal type APIs

/// Implementation for root signals
impl<R, I> Signal<R, I>
where
    R: PartialEq,
{
    pub fn new<F>(callback: F, init: I) -> Self
    where
        F: Fn(I) -> R + 'static,
    {
        let result = callback(init);
        Self(Rc::new(_Signal {
            is_queued: Cell::new(false),
            callback: Box::new(callback),
            internal: RefCell::new(SignalInternal::new(result)),
        }))
    }

    /// Run the signal with the current inputs concurrenctly with other signals
    pub fn schedule(&self, input: I, sched: &Scheduler) {
        let res = (self.0.callback)(input);
        self.0.internal.borrow_mut().propagate(res, sched);
    }

    /// Run the signal with the current inputs
    pub fn run(&self, input: I) {
        Scheduler::run(|sched| self.schedule(input, sched));
    }
}

/// Implementation for derived signals
impl<R> Signal<R, ()>
where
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

    #[doc(hidden)]
    pub fn add_parents<const N: usize>(&self, parents: [Box<dyn FnOnce(WeakSignal)>; N]) {
        for parent in parents {
            parent(Rc::downgrade(&self.0) as WeakSignal);
        }
    }
}

//////////////////////////////////////////////////////////// Macro

pub use declarative_macros::signal;

//////////////////////////////////////////////////////////// Tests

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, ops::AddAssign, rc::Rc};

    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

    use crate::signals::{SignalTrait, signal};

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

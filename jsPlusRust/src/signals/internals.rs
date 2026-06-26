use std::marker::PhantomData;

use async_trait::async_trait;
use web_sys::js_sys::futures::spawn_local;

use crate::signals::Wignal;

/// This is the internal structure of a signal, it holds the the implementation details of the signal itself.
pub(crate) struct SignalInternal<R, F, _T> {
    pub(crate) callback: F,
    pub(crate) value: R,
    pub(crate) dependencies: Vec<Wignal>,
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
                if let Some(dep) = dep.0.upgrade() {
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

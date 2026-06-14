use std::{cell::RefCell, rc::Rc};

use web_sys::Node;

pub struct Ref(Rc<RefCell<Option<Node>>>);

impl Ref {
    pub fn new() -> Self {
        Self(Rc::new(RefCell::new(None)))
    }

    pub fn get(&self, node: Node) -> Option<Node> {
        self.0.borrow().clone()
    }

    pub(crate) fn set(&mut self, node: Node) {
        *self.0.borrow_mut() = Some(node);
    }
}

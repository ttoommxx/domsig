use wasm_bindgen::JsValue;
use web_sys::Element;

use crate::templates::{Ctx, ParseAttr};

pub struct ContextProvider<T> {
    pub(crate) name: String,
    pub(crate) value: T,
}

impl<T> ContextProvider<T> {
    pub fn new(name: String, value: T) -> Self {
        ContextProvider { name, value }
    }

    // pub fn find<'a, T>(node: &'a str, name: &'a str) -> &'a T {

    // }
}

impl<T> ParseAttr<ContextProvider<T>> for ContextProvider<T> {
    fn adapt(self, node: &Element, attr: &str, ctx: &mut Ctx) -> Result<(), JsValue> {
        // todo: attach a callback to element that looks up some mapping (maybe the mapping lives in ctx?)
        Ok(())
    }
}

fn _test() {
    // CAN DO THE FOLLOWING:
    // attach an event to a node, with a specific name
    // send an event to that node with a paylod (string - name, typeid - type)
    // then check the event takes these two and checks if they exists
    // the event set some cell rc with a clone of what they have
    // return a reference of it
    //
    //
    use web_sys::Node;
    trait ContextProvider {
        fn test_node(node: &Node) {
            // so this trait is to test the parent - I suppose you
            // can write some logic to "read" this struct from the parent - gotta think of a way to do this though..
            // so maybe attach a context provider object to the node itself and it's templated ..... mmm still not super sure
            // maybe I have to do something unsafe, like attach a void element and read the type at runtime, if possible
        }
    }

    struct MyContext;
    fn context_prov<M>() {}
    context_prov::<MyContext>(
        // now given the struct, how do we find the parent.. ? traits!!
    );
}

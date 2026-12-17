use std::{debug_assert_matches, rc::Rc};

use wasm_bindgen::{JsCast, JsValue, prelude::ScopedClosure};
use web_sys::{EventTarget, History, Location, PopStateEvent, js_sys, window};

pub struct Router {
    // memorize various objects, out of convenience
    history: History,
    location: Location,
    default_page: String,
    serve_callback: Rc<dyn Fn(&str, &JsValue)>,
    _popstate: ScopedClosure<'static, dyn Fn(PopStateEvent)>,
}

impl Drop for Router {
    fn drop(&mut self) {
        let popstate = &self._popstate;
        let res = js_sys::global()
            .unchecked_into::<EventTarget>()
            .remove_event_listener_with_callback("popstate", popstate.as_ref().unchecked_ref());
        debug_assert_matches!(res, Ok(_), "Failed to remove the router popstate");
    }
}

impl Router {
    // Initialize with the following attributes:
    //
    // `default_page`: optional default page
    //
    // `get_history`: given a page, return an optional state (js value) for the browser and an optional url
    //
    // `serve_callback`: call at the end, user defined callback
    pub fn new<S>(serve_callback: S, default_page: String) -> Result<Router, JsValue>
    where
        S: Fn(&str, &JsValue) + 'static,
    {
        let window = window().ok_or(JsValue::from("Window not found"))?;
        let history = window.history()?;
        let location = window.location();
        let serve_callback = Rc::new(serve_callback);

        // attach a global event handler for the pop state navigation
        let popstate = {
            let serve_callback = serve_callback.clone();
            ScopedClosure::<'static, dyn Fn(PopStateEvent)>::new(move |e: PopStateEvent| {
                let path = window.location().pathname();
                let page = path.as_deref().unwrap_or("/");
                let state = e.state();
                serve_callback(page, &state);
            })
        };
        js_sys::global()
            .unchecked_into::<EventTarget>()
            .add_event_listener_with_callback("popstate", popstate.as_ref().unchecked_ref())?;

        Ok(Self {
            history,
            location,
            default_page,
            serve_callback,
            _popstate: popstate,
        })
    }

    pub fn restore(&self, state: &JsValue) -> Result<(), JsValue> {
        let page_restore = if let Ok(page) = self.location.pathname()
            && &page != "/"
            && !page.is_empty()
        {
            page
        } else {
            self.default_page.clone()
        };
        self.navigate(&page_restore, state)
    }

    pub fn replace(&self, page: &str, state: &JsValue) -> Result<(), JsValue> {
        self.history.replace_state_with_url(state, "", Some(page))?;
        (self.serve_callback)(page, state);
        Ok(())
    }

    pub fn navigate(&self, page: &str, state: &JsValue) -> Result<(), JsValue> {
        self.history.push_state_with_url(state, "", Some(page))?;
        (self.serve_callback)(page, state);
        Ok(())
    }
}

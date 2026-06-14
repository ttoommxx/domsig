use web_sys::{Document, HtmlTemplateElement, wasm_bindgen::JsCast, window};

pub(crate) fn doc() -> Document {
    window()
        .expect("No window found")
        .document()
        .expect("No document found")
}

pub(crate) fn new_template() -> HtmlTemplateElement {
    doc()
        .create_element("template")
        .expect("Cannot create template")
        .unchecked_into::<HtmlTemplateElement>()
}

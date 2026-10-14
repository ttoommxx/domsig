/// Create a style object by passing a dictionary like list {a: b, c: d, ...}.
///
/// The keys (a, c) are converted to string literals, the values (b, d) are simply converted to String by calling to_string().
#[macro_export]
macro_rules! style {
    ($($property:tt : $value:expr),*) => {{
        use std::{collections::HashMap, borrow::Cow};
        use jrs_plus::templates::Style;

        let map: HashMap<Cow<'static, str>, String> = HashMap::from([
            $(
                (Cow::from(jrs_plus::utils::__to_str!($property)), $value.to_string())
            ),*
        ]);
        Style::new(map)
    }};
}

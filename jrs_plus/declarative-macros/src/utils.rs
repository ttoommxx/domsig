#[macro_export]
macro_rules! __console_debug {
    ($msg_type:ident $(, $arg:expr)*) => {{
        #[cfg(all(debug_assertions, test))]
        {
            let arr = ::web_sys::js_sys::Array::new();
            $( arr.push(&$arg.into()); )*
            ::web_sys::console::$msg_type(&arr);
        }
    }};
}

/// Convert an identifier or a literal to a str.
#[macro_export]
macro_rules! __to_str {
    ($i:ident) => {
        stringify!($i)
    };
    ($i:literal) => {
        $i
    };
    ($($tt:tt)*) => {
        compile_error!("Cannot convert token to string.");
    };
}

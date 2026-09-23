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
#[macro_export]
macro_rules! signal {
    ($input:expr => $callback:expr) => {
        jrs_plus::signals::Signal::new($callback, $input)
    };

    ($callback:expr $(, $sig:ident)*) => {{
        #[allow(unused_imports)]
        use jrs_plus::signals::{Signal, SignalTrait};

        $( let $sig = $sig.to_owned(); )*
        let parents = [ $( $sig.to_callback_add_dependencies() ,)* ];

        let callback = move |_: ()| ($callback)( $( SignalTrait::get(&$sig).as_ref(), )* );
        let signal = Signal::new(callback, ());

        signal.add_parents(parents);

        signal
    }};
}

/// Create a new async signal. Each signal starts with
/// - {function}, {signal1}, {signal2}, ... (derived signals)
/// - {initial value} => {function} (root signals)
///
/// The function should accept one argument per parent signal, whose type (which has to be specified),
/// is a reference to the type. For example
///
/// # Examples
///
/// ```
/// async {
///     let signal_1 = async_signal!(async || 1_u32).await;
///     let signal_2 = async_signal!("tommaso_n" => async |s| s.to_string()).await;
///     let signal_3 = async_signal!(
///         async |n: &u32, name: &str| format!("{name}_{n}"), signal_1, signal_2
///     );
/// }
/// ```
///
/// Sync and async signals can be combined at will.
///
/// Signals are very aggressively dropped by the compiler as they are 'static, so it is always recommended to
/// tie them to the lifetime of another object if they don't have children.
/// The framework takes care of this when using them within `html!`,
/// otherwise it is recommended to use `Ctx::register_value`.
#[macro_export]
macro_rules! async_signal {
    ($input:expr => $callback:expr) => {
        jrs_plus::signals::AsyncSignal::new($callback, $input)
    };

    ($callback:expr $(, $sig:ident)*) => { async {
        #[allow(unused_imports)]
        use jrs_plus::signals::{AsyncSignal, SignalTrait};

        $( let $sig = $sig.to_owned(); )*
        let parents = [ $( SignalTrait::to_callback_add_dependencies(&$sig) ,)* ];

        let callback = async move |_: ()| ($callback)( $( SignalTrait::get(&$sig).as_ref(), )* ).await;
        let signal = AsyncSignal::new(callback, ()).await;

        signal.add_parents(parents);

        signal
    }};
}

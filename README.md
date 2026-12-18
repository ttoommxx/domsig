# Domsig

**Domsig** is a reactive frontend framework for the web, written in Rust. It combines signals with a native, HTML-like syntax that turns Rust expressions into DOM nodes.

## Introduction

I started this project in 2025 as a small jQuery plugin to help build my mother's website. I later moved it from JavaScript to Rust because I love Rust's type system, and made this project into a standalone framework.

As I grew as a developer, the project grew with me. I kept refining it, putting my time and care into turning a quick solution into a tool that could meet my needs—and, I hope, help other people too.

> 💡 **Made by a human**  
> AI may be used to help write code, discuss design, review changes, and prepare documentation. A human must review all AI-generated code in full before it is accepted into Domsig. Contributors should ensure every AI-generated code change receives the same complete human review.

## Index

- [How it works](#how-it-works)
  - [Setup](#setup)
  - [Example](#example)
- [HTML templating](#html-templating)
  - [Syntax](#syntax)
  - [HTML in HTML](#html-in-html)
  - [Fragments and errors](#fragments-and-errors)
  - [Built-in conversions](#built-in-conversions)
  - [Async template content](#async-template-content)
  - [Styles](#styles)
- [Signals](#signals)
  - [Root and derived signals](#root-and-derived-signals)
  - [Signals in templates](#signals-in-templates)
  - [Asynchronous signals](#asynchronous-signals)
  - [Scheduling updates](#scheduling-updates)
- [Lifecycle and DOM integration](#lifecycle-and-dom-integration)
  - [Event callbacks](#event-callbacks)
  - [Lifecycle callbacks](#lifecycle-callbacks)
  - [ContextProvider](#contextprovider)
  - [Ref](#ref)
- [Routing](#routing)
- [Practical patterns](#practical-patterns)
  - [Navigation from a child](#navigation-from-a-child)
  - [Image loading feedback](#image-loading-feedback)

## How it works

Domsig lets you describe HTML elements and attach Rust data and behavior to them. To be reactive, it uses signals which hold values and form a dependency graph: when a signal's value changes, dependent signals run and update the DOM.

### Setup

Install `wasm-pack`:

```bash
cargo install wasm-pack
```

In your Rust application crate, set `crate-type = ["cdylib"]` in `Cargo.toml`, then add Domsig, `wasm-bindgen`, and `web-sys`:

```bash
cargo add domsig wasm-bindgen web-sys futures
```

To serve your website, build the browser package:

```bash
wasm-pack build --target web
```

Copy the generated `pkg/` directory into the static files served by your web server, alongside `index.html`.

### Example

The HTML page imports the generated module, initializes WebAssembly, and calls the Rust `mount_app` entry point.

```html
<!DOCTYPE html>
<html lang="en">
  <head>
    <meta name="author" content="ttoommxx" />
    <title>Counter</title>
  </head>
  <body>
    <script type="module">
      import init, { mount_app } from './pkg/counter.js';
      init().then(mount_app);
    </script>
  </body>
</html>
```

The Rust entry point builds and mounts the app:

```rust
use domsig::{doc, signals::{SignalTrait, signal}, templates::html};
use wasm_bindgen::prelude::wasm_bindgen;

#[wasm_bindgen]
pub fn mount_app() {
    const LIMIT: u32 = 10;

    let count = signal!(0_u32 => |n| n);
    let count_text = signal!(|n: &u32| html!({ format!("Count: {n}") }), count);
    let clicks_until_reset = signal!(|n: &u32| html!({ format!("{} clicks until reset", LIMIT - n) }), count);

    let app = html!(
        <div>
            <button click={move || count.run((*count.get() + 1) % LIMIT)}>
                "Add one"
            </button>
            <p>{ count_text }</p>
            <p>{ clicks_until_reset }</p>
        </div>
    );

    doc().unwrap().body().unwrap().append_child(&app).unwrap();
}
```

The button updates the root signal; its dependent signals update both text paragraphs.

## HTML templating

### Syntax

`html!` turns HTML-like Rust syntax into an `HtmlElement` (a `DocumentFragment` to be precise). The syntax is similar to `jsx` and it supports literals, strings and braced Rust expressions.

```rust
use domsig::templates::html;

let title = "Hello";
let page = html!(
    <section class="welcome">
        <h1>{ title }</h1>
        <input type="text" disabled />
    </section>
);
```

Attribute names can be identifiers, quoted strings, or braced expressions; attribute values are string literals or braced expressions.

Comments (`<!-- "comment" -->`) are also supported.

### HTML in HTML

You can compose templates by inserting the fragment returned by one function into another:

```rust
use domsig::templates::html;
use web_sys::DocumentFragment;

fn greeting() -> DocumentFragment {
    html!(<h1>"Hello!"</h1>)
}

fn page() -> DocumentFragment {
    html!(
        <main>
            { greeting() }
            <p>"Welcome to my page."</p>
        </main>
    )
}
```

### Fragments and errors

An empty `html!()` creates an empty fragment. Use `html!(? ...)` when template construction errors should be returned as `Result<DocumentFragment, JsValue>`. Without `?`, those errors panic.

### Built-in conversions

Braced content can be a string, DOM element, or `()`. To insert multiple values, wrap an object that implements `IntoIterator` (such as `Vec` and `Option`) in `Each`; each item uses the same conversions. 

For example, build a vector of fragments and wrap a slice in `Each`:

```rust
use domsig::templates::{Each, html};

let items = vec![
    html!(<li>"First"</li>),
    html!(<li>"Second"</li>),
];
let list = html!(<ul>{ Each(items.as_slice()) }</ul>);
```

### Async template content

Use `boxed_local()` to put async content in a template:

```rust
use domsig::templates::html;
use futures::FutureExt;

let message = async {
    html!(<p>"Hello from an async template."</p>)
}.boxed_local();

let page = html!(<main>{ message }</main>);
```

Domsig adds the content when it's ready.

### Styles

Use `style!` to create a `Style` value and pass it to an element as a braced attribute. Domsig applies its properties as inline CSS on HTML elements.

```rust
use domsig::templates::{html, style};

let panel_style = style! {
    display: "flex",
    "font-size": "1rem",
};
let panel = html!(<section { panel_style }>
    "A styled panel"
</section>);
```

## Signals

Signals compute and propagate values. A root signal computes its value from an input; a derived signal computes from other signals and updates when their results change.

### Root and derived signals

Create a root signal with an initial input and a callback. Create a derived signal by naming its parent signals after the callback.

```rust
use domsig::signals::{SignalTrait, signal};

let counter_1 = signal!(0_u32 => |value| value);
let counter_2 = signal!(0_u32 => |value| value);
let count_total = signal!(
    |value_1: &u32, value_2: &u32| *value_1 + *value_2,
    counter_1,
    counter_2,
);

assert_eq!(*count_total.get(), 0);
counter_1.run(3);
assert_eq!(*count_total.get(), 3);
counter_2.run(4);
assert_eq!(*count_total.get(), 7);
```

`get()` accesses the current result. Use `run(input)` to update a root signal and `trigger()` to recompute a derived signal from its current parents.

By default, signal results must implement `PartialEq`, and dependents run only when the result changes. Add `!` after the opening parenthesis to always propagate, including for results that do not implement `PartialEq`:

```rust
let value = signal!(! 0_u32 => |value| value);
let doubled = signal!(! |value: &u32| value * 2, value);
```

### Signals in templates

Putting a signal in a template binds its output to the DOM. A child signal must produce a DOM node or fragment; returning `html!` is a convenient way to turn an object into a fragment. When the result changes, Domsig replaces the previous result with the new one.

String-valued signals can also update supported attributes, and signals returning `Style` are also supported. 

The example binds child content, an attribute, and a style to one button:

```rust
use domsig::{
    signals::{SignalTrait, signal},
    templates::{html, style},
};
use web_sys::DocumentFragment;

fn Counter() -> DocumentFragment {
    const LIMIT: u32 = 10;

    let count = signal!(0_u32 => |value| value);
    let label = signal!(|value: &u32| html!({ format!("Count: {value}") }), count);
    let tooltip = signal!(|value: &u32| format!("Count is {value}"), count);
    let button_style = signal!(! |value: &u32| {
        if *value == 0 {
            style! { opacity: "0.6" }
        } else {
            style! { opacity: "1" }
        }
    }, count);

    html!(
        <button title={ tooltip } { button_style }
            click={move || count.run((*count.get() + 1) % LIMIT)}
        >
            { label }
        </button>
    )
}
```

### Asynchronous signals

Use `async_signal!` when a signal's callback needs to await work. Creating an async signal evaluates its initial result, so await the macro. Updating an async root uses `run(input).await`; triggering an async derived signal uses `trigger().await`.

```rust
use domsig::signals::{SignalTrait, async_signal};

async fn example() {
    let value = async_signal!(async || 3_u32).await;
    let doubled = async_signal!(async |value: &u32| *value * 2, value).await;
    let always_value = async_signal!(! async || 3_u32).await;

    assert_eq!(*doubled.get(), 6);
}
```

If dependency changes trigger multiple overlapping runs of an async derived signal, all futures continue, but only the result from the most recently started run is propagated. Older work is not cancelled; its result is discarded.

### Scheduling updates

`run` and `trigger` schedule a run for a single update, which propagates through dependent signals. To update several roots together, call their `schedule` methods inside one scheduler callback. Domsig queues dependent signals and deduplicates them, so a derived signal shared by multiple parents runs once.

```rust
use domsig::signals::{Scheduler, signal};

let left = signal!(0_u32 => |value| value);
let right = signal!(0_u32 => |value| value);

Scheduler::run(|scheduler| {
    left.schedule(1, scheduler);
    right.schedule(2, scheduler);
});
```

Use `Scheduler::async_run` for the same batching pattern with async signals; await each async `schedule` call inside its callback.

## Lifecycle and DOM integration

When a template uses signals, event handlers, lifecycle callbacks, or context providers, Domsig adds a hidden lifecycle element to own their state and clean them up when disconnected.

Clearing a parent's children disconnects this element too, so remove only the intended nodes or the associated state will be dropped.

### Event callbacks

Event attributes accept a callback with the event as an argument or a callback with no arguments. Domsig removes the listener when the element disconnects.

```rust
use domsig::templates::html;
use web_sys::{DocumentFragment, Event};

fn button() -> DocumentFragment {
    html!(
        <button
            click={move |event: Event| {
                let _event_name = event.type_();
            }}
            focus={|| {}}
        />
    )
}
```

### Lifecycle callbacks

A callback attached to an element runs when it connects. If it returns another callback, that callback runs when the element disconnects.

```rust
use domsig::templates::html;
use web_sys::DocumentFragment;

fn panel() -> DocumentFragment {
    let lifecycle = || {
        // Connection work goes here.
        || {
            // Disconnect cleanup goes here.
        }
    };

    html!(<section { lifecycle } />)
}
```

### ContextProvider

Attach a value to an element with `ContextProvider(value)`. From a descendant node, `find` searches upward for the nearest provider with the same type. Its callback receives `Some(&value)` when one is found, or `None` otherwise.

```rust
use domsig::templates::{ContextProvider, html};
use web_sys::{DocumentFragment, Node};

fn page() -> DocumentFragment {
    let account = ContextProvider(42_u32);
    html!(
        <main { account }>
            <button>"Read account context"</button>
        </main>
    )
}

fn read_account(node: &Node) {
    ContextProvider::<u32>::find(node, |account| {
        if let Some(account) = account {
            let _account_id = *account;
        }
    });
}
```

### Ref

`Ref` points to a DOM element. Cloning a `Ref` gives shared access to the same reference; setting it again makes all clones point to the latest element. Use `get()` to access it.

```rust
use domsig::templates::{Ref, html};
use web_sys::DocumentFragment;

fn form() -> DocumentFragment {
    let input_ref = Ref::new();
    let input_for_callback = input_ref.clone();

    html!(
        <div>
            <input { input_ref } />
            <button click={move || {
                if let Some(input) = input_for_callback.get() {
                    let _current_value = input.get_attribute("value");
                    input.set_attribute("value", "Updated").unwrap();
                }
            }}>
                "Update input"
            </button>
        </div>
    )
}
```

## Routing

Routing lets you navigate between pages while updating the browser tab's history.

```rust
use domsig::{doc, router::Router};
use wasm_bindgen::JsValue;

let router = Router::new(
    |page, _state| doc().unwrap().set_title(page),
    "/".into(),
).unwrap();

router.navigate("/page", &JsValue::NULL).unwrap();
```

Store the `Router` somewhere long-lived, such as a thread-local static or a node high in the DOM tree. Dropping it removes its browser back/forward listener.

## Practical patterns

### Navigation from a child

Store the router on an ancestor with `ContextProvider`, then find it from a descendant's event callback to navigate:

```rust
use domsig::{doc, router::Router, templates::{ContextProvider, html}};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{DocumentFragment, Event, Node};

fn navigation() -> DocumentFragment {
    let router = ContextProvider(Router::new(
        |page, _state| doc().unwrap().set_title(page),
        "/".into(),
    ).unwrap());

    html!(
        <nav { router }>
            <button click={move |event: Event| {
                let node: Node = event.current_target().unwrap().dyn_into().unwrap();
                ContextProvider::<Router>::find(&node, |router| {
                    if let Some(router) = router {
                        router.navigate("/page", &JsValue::NULL).unwrap();
                    }
                });
            }}>
                "Open page"
            </button>
        </nav>
    )
}
```

### Image loading feedback

Use the image's `load` and `error` events to update a signal, then derive its status text and style from that state:

```rust
use domsig::{signals::signal, templates::{html, style}};
use web_sys::DocumentFragment;

#[derive(Clone, Copy, PartialEq)]
enum ImageStatus {
    Loading,
    Loaded,
    Failed,
}

fn image_with_feedback(src: &str) -> DocumentFragment {
    let state = signal!(ImageStatus::Loading => |value| value);
    let image_style = signal!(! |state: &ImageStatus| match state {
        ImageStatus::Loading => style! { opacity: "0.5" },
        ImageStatus::Loaded => style! { opacity: "1" },
        ImageStatus::Failed => style! { opacity: "0.25" },
    }, state);
    let message = signal!(|state: &ImageStatus| {
        let text = match state {
            ImageStatus::Loading => "Loading image…",
            ImageStatus::Loaded => "Image loaded.",
            ImageStatus::Failed => "Could not load image.",
        };
        html!(<p>{ text }</p>)
    }, state);

    let loaded = state.clone();
    let failed = state.clone();
    html!(
        <figure>
            <img src={src} alt="" { image_style }
                load={move || loaded.run(ImageStatus::Loaded)}
                error={move || failed.run(ImageStatus::Failed)}
            />
            { message }
        </figure>
    )
}
```

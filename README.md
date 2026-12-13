# Domsig

**Domsig** is a reactive frontend framework for the web, written in Rust. It combines signals with a native, HTML-like syntax that turns Rust expressions into DOM nodes.

## Introduction

I started this project in 2025 as a small jQuery plugin to help build my mother's website. I later moved it from JavaScript to Rust because I love Rust's type system.

As I grew as a developer, the project grew with me. I kept refining it, putting my time and care into turning a quick solution into a tool that could meet my needs—and, I hope, help other people too.

> 💡 **Made by a human**  
> All code in Domsig was written 100% by a human. AI has only been used to discuss improvements and help write the documentation.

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
- [Documentation todo](#documentation-todo)
  - [Routing](#routing)
  - [Build and utilities](#build-and-utilities)
  - [Rosa Cimbra examples](#rosa-cimbra-examples)

## How it works

Domsig lets you describe HTML elements and attach Rust data and behavior to them. Signals hold values and form a dependency graph: when a signal's value changes, dependent signals run and can update the DOM.

### Setup

Install `wasm-pack`:

```bash
cargo install wasm-pack
```

In your Rust application crate, set `crate-type = ["cdylib"]` in `Cargo.toml`, then add Domsig and `wasm-bindgen`:

```bash
cargo add domsig wasm-bindgen
```

Build the browser package:

```bash
wasm-pack build --target web
```

and copy the generated `pkg/` directory into the static files served by your web server, alongside `index.html`.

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

The Rust entry point builds the root DOM fragment and appends it to the document. The button updates a signal, and dependent signals update the displayed text.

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
            <button click = { move || count.run((*count.get() + 1) % LIMIT) }>
                "Add one"
            </button>
            <p>{ count_text }</p>
            <p>{ clicks_until_reset }</p>
        </div>
    );

    doc().unwrap().body().unwrap().append_child(&app).unwrap();
}
```

`html!` builds DOM nodes from markup-like syntax and accepts strings as text content. The button increments the root signal; the dependent signals format its value as text and update their paragraphs whenever the count changes.

## HTML templating

### Syntax

`html!` turns HTML-like Rust syntax into a `DocumentFragment`. Use matching opening and closing tags, and end self-closing elements with `/>`. Put text in string literals and Rust expressions in braces; braced expressions are evaluated while building the fragment.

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

The macro also accepts comments (`<!-- "comment" -->`) and multiple sibling nodes.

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

Braced content can be a string, DOM node, element, fragment, or `()`. `Option`, `Vec`, arrays, and slices are also supported when their items can be converted; arbitrary iterators must first be collected into a supported type. String attribute values and selected framework types also have built-in conversions.

For example, build a vector of fragments and pass a slice into a braced expression:

```rust
use domsig::templates::html;

let items = vec![
    html!(<li>"First"</li>),
    html!(<li>"Second"</li>),
];
let list = html!(<ul>{ items.as_slice() }</ul>);
```

### Async template content

When a future (to be precise, boxed local `'static` future) is inserted into a template, Domsig awaits it and templates its output using the same built-in conversions. For example, a future that resolves to a `Vec<DocumentFragment>` renders its items just like inserting that vector directly.

### Styles

Use `style!` to create a `Style` value and pass it to an element as a braced attribute. Domsig applies its properties as inline CSS on HTML elements. Property names can be identifiers or quoted strings; values are converted to strings.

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

Signals compute and propagate values. A root signal computes its value from an input; a derived signal computes it from other signals and updates when their results change.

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

`get()` returns the current result in an `Rc`. Use `run(input)` to update a root signal and `trigger()` to recompute a derived signal from its current parents.

Signal results must implement `PartialEq`; dependents run only when the result changes.

### Signals in templates

Putting a signal in a template binds its output to the DOM. A child signal must produce a DOM node or fragment; returning `html!` is a convenient way to turn text into a fragment. When its result changes, Domsig replaces the nodes between that binding's marker comments. It updates that region directly instead of diffing a virtual DOM.

String-valued signals can also update supported string attributes, and a `Style` signal (passed via braced expression) updates inline CSS properties. `Style` results are always treated as changed and re-applied. The following example binds all three kinds of output to one button:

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
    let button_style = signal!(|value: &u32| {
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

`Counter` returns the fragment directly. Its DOM bindings remain active while the fragment is connected and are released when its lifecycle component disconnects.

### Asynchronous signals

Use `async_signal!` when a signal's callback needs to await work. Creating an async signal evaluates its initial result, so await the macro. Updating an async root uses `run(input).await`; triggering an async derived signal uses `trigger().await`.

```rust
use domsig::signals::{SignalTrait, async_signal};

async fn example() {
    let value = async_signal!(async || 3_u32).await;
    let doubled = async_signal!(async |value: &u32| *value * 2, value).await;

    assert_eq!(*doubled.get(), 6);
}
```

If dependency changes trigger multiple overlapping runs of an async derived signal, all futures continue, but only the result from the most recently started run is propagated. Older work is not cancelled; its result is discarded.

### Scheduling updates

`run` and `trigger` start a scheduler for a single update, which propagates through dependent signals. To update several roots together, call their `schedule` methods inside one scheduler callback. Domsig queues dependent signals and deduplicates them, so a derived signal shared by multiple parents runs once.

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

When creating an html element via `html!`, Domsig attaches a hidden lifecycle element to its DOM to own signal bindings, values, and callbacks. On disconnect, it drops the values and runs registered cleanup callbacks.

Clearing a parent's children disconnects this element too, so remove only the intended nodes or the associated state will be dropped.

### Event callbacks

Event attributes accept a callback with the event as an argument or a callback with no arguments. Domsig removes the listener when the containing lifecycle component disconnects.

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

`Ref` stores a weak reference to one DOM element and can only be set once. Cloning a `Ref` gives shared access to the same reference. This lets one element's callback inspect or update another element; `get()` returns an `Option<Element>`.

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

## Documentation todo

### Routing

- [ ] Show `Router` setup, restore, navigate, replace, and browser back/forward behavior, including how route state is passed to the serving callback.

### Build and utilities

- [ ] Cover `doc()` and exported utility macros where useful. Give reproducible WebAssembly setup and build steps, including the target, `wasm-pack --target web`, generated JS/WASM files, and browser module initialization.

### Rosa Cimbra examples

- [ ] Use real patterns from Rosa Cimbra for routing, context, async-loaded content, interactive styles, references, event handlers, and error/loading states.

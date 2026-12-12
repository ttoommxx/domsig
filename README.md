# Domsig

**Domsig** is a reactive frontend framework for the web, written in Rust. It combines signals with a native, HTML-like syntax that turns Rust expressions into DOM nodes.

## Introduction

I started this project in 2025 as a small jQuery plugin to help build my mother's website. I later moved it from JavaScript to Rust because I love Rust's type system.

As I grew as a developer, the project grew with me. I kept refining it, putting my time and care into turning a quick solution into a tool that could meet my needs—and, I hope, help other people too.

> 💡 **Made by a human**  
> All code in Domsig was written 100% by a human. AI has only been used to discuss possible improvements and help write the documentation.

## Index

- [How it works](#how-it-works)
  - [Setup](#setup)
  - [Example](#example)
- [HTML templating](#html-templating)
  - [Syntax](#syntax)
  - [Fragments and errors](#fragments-and-errors)
  - [Built-in conversions](#built-in-conversions)
- [Documentation todo](#documentation-todo)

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

Build the browser package (assuming the application crate is named `counter`; `wasm-pack` writes to `pkg/` by default):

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

### Fragments and errors

An empty `html!()` creates an empty fragment. Use `html!(? ...)` when template construction errors should be returned as `Result<DocumentFragment, JsValue>`. Without `?`, those errors panic.

### Built-in conversions

Braced content can be a string, DOM node, element, fragment, or `()`. `Option`, `Vec`, arrays, and slices are also supported when their items can be converted; arbitrary iterators must first be collected into a supported type. String attribute values and selected framework types, such as `Style` and `Ref`, have built-in conversions too.

For example, build a vector of fragments and pass a slice into a braced expression:

```rust
use domsig::templates::html;

let items = vec![
    html!(<li>"First"</li>),
    html!(<li>"Second"</li>),
];
let list = html!(<ul>{ items.as_slice() }</ul>);
```

## Documentation todo

- [ ] Document synchronous signals: root and derived signals, dependency graphs, `get`, `run`, `trigger`, and DOM updates.
- [ ] Explain that signal-driven node content replaces the range between marker comments; Domsig does not diff a virtual DOM.
- [ ] Explain that signals require `PartialEq` results and dependencies run only when a result changes; note the special always-changed behavior of `Style`.
- [ ] Document asynchronous signals, including initialization (and when `.await` is needed), dependencies, triggering, and latest-result-wins behavior; clarify that stale callbacks still run but their results are ignored.
- [ ] Explain scheduler batching and deduplication, and show when `schedule`/`Scheduler::run` are useful compared with `run`/`trigger`.
- [ ] Explain automatic signal and value cleanup when the associated DOM component disconnects. Clarify that `Ctx::register_value` is currently crate-private, so application code cannot call it directly.
- [ ] Show event attributes with both event-taking and zero-argument callbacks, and explain how listeners are removed on DOM disconnect.
- [ ] Show lifecycle callback attributes for connect/disconnect work, including returning a cleanup closure; distinguish these template attributes from the internal `Ctx` methods.
- [ ] Explain `Ref` and weak DOM references, including that `Ref` is set once, how to clone it for shared access, and examples of reading and mutating elements.
- [ ] Document `ContextProvider` creation and lookup through the DOM tree, including nearest-ancestor resolution, type matching, and the optional result when no provider exists.
- [ ] Show `Style` and `style!`, including static and signal-driven styles and the supported property/value forms.
- [ ] Document futures rendered through templates, including the required boxed local `'static` future, supported output conversions, and how fallible/empty outputs behave.
- [ ] Show `Router` setup, restore, navigate, replace, and browser back/forward behavior, including how route state is passed to the serving callback.
- [ ] Cover `doc()` and exported utility macros where useful. Give reproducible WebAssembly setup and build steps, including the target, `wasm-pack --target web`, generated JS/WASM files, and browser module initialization.
- [ ] Use real patterns from Rosa Cimbra for routing, context, async-loaded content, interactive styles, references, event handlers, and error/loading states.

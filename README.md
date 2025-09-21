# jsPlus

An embeddable framework with minimal footprint and zero bloat. This framework is
"dump and play", meaning that you can import it straight from javascript and use
it in the browser, without the need of any build tool or server-side assistant.

## Why I developed this framework

I started working with React knowing enough javascript to understand that
something was off. I understand the beauty of having a power house doing the
homework for you, but if you are aeger to learn and use low level features of a
language like javascript, React can slowly become... annoying. It's an amazing
framework that made the life at work a million time easier, but it's not
necessary and it's not what everyone needs for any project. So I made a
framework that would work they way I need it to work.

Most notably, I needed:

- asynchronous components

- quickly prototype without the need of a build tool

- vanilla javascript

- no virtual DOM

Before I delve deeper into explaining how to use this framework, let me give a
bit of background on how it came to be.

It actually all started from.. jQuery.

Yep, jQuery.

At work I was using React but at home, you heard it, jQuery.

Why you might wonder. Well, mostly because I just wanted vanilla js, no build
tools and an easy way of doing animation (which jQuery is great at it, btw).

To be fair, if you are working on a solo project, jQuery is actually alright.
But yeah, what is definitely lacking is templating. So this project actually
started as a templating plugin for jQuery, and with minimal modifications it can
still made into such!

## `_$` template

This function is used for templaing. Use it for string templating with extra
objects, pretty straightforward. It supports 5 types of elements:

- Nodes:

```
_$`<div>${node}</div>`
```

- Objects for css styling

```
_$`<p _$style=${{color: "blue"}}>Hello world</p>`
```

- Objects for events

```
_$`<button _$on=${{click: () => console.log("ciao!")}}>Click me!</button>`
```

- Objects for references

```
const ref = {};
_$`<div _$ref=${ref}>Reference me!</div>`
```

- Promises

```
_$`${
  fetch("list_of_toys")
    .then(res => res.json())
    .then(toys => `<p>${toys.join(",")}</p>`)
  }`
```

Promises get turned into HTML elements which are substituted by the result of
the promise itself, templated.

It is possible to pass nested lists to the templating function `_$`, these will
just be rendered as if they were being passed directly. Moreover, falsy objects
are skipped, so remeber to convert your zeros to strings!

This function returns a Node (a document fragment to be precise).

...continuing the story, with this template and jQuery you can actually,
unsurprisingly, get pretty far. But I would still not call this "dump and play",
setting up a website with these two tools requires quite a lot of boiler plate.

Here comes the need for React-ivity.

## `_$$` component

Virtual DOM is amazing, and complicated, and hard to deal with. Well, I didn't
need it, so I didn't try to make anything similar, simpler isn't it?

The function `_$$` passed through many iterations, but the core idea stayed the
same throughout each version: create "marker nodes", and whatever is in between
or inside is the render result of your component. So to update your component,
wipe out what's in it and add new nodes. Pretty straightforward, standard web
dev approach.

I initially set up the two nodes to be comments and had a top observer
triggering actions depending on their connected state, but this seemed a bit
slow and, more importantly, was pushing me further away from what I wanted to
have, which was a fully embeddable framework. So I just changed my framework to
use a custom element, with `connectedCallback` and `disconnectedCallback`
properties and place everything in it instead. Setting `display: contents` makes
it effectively invisible, so that the user does not necessarily know this
element exists at all. Pretty simple! Yes, if it wasn't that this would prevent scaling. After thinking, and thinking, and thinking, I arrived at the conclusion that the two comment nodes where perfect, with a (not so tiny) change.

`_$$` decorates the "reactive" function, async or not. Here is a summary of what
it can do:

- decorate sync and async functions:

```
const AsyncFun = _$$(async function Toys() {
    const toys = await fetch("list_of_toys").then(res => res.json());

    return toys.join(",");
})
```

- use states

```
const StatefulFun = _$$(function(init_count) {
    this._$$_react.count ??= init_count;
    return _$`<p>${"" + this._$$_react.count}</p>`;
})
```

- to prevent leaks and allow for proper clean up, run `_$$_remove` on a top node/each one of a component including the comment delimiters:
```
const Fun = _$$(function Toys() {
    return _$`<p>Car</p><p>Dog</p>`;
})

const d = document.createElement("div");
d.append(Fun());
document.body.append(d);
_$$_remove(d);
```

### Hooks

States come with a few hooks:

- `_$$_render`: render a new state state, renders are batched via microqueue;

- `_$$_find_shared`: find a shared property in a parent element, for example a
  symbol;

- `_$$_post_render`: run after a new render, synchronously. Call it with a
  function, which is collected and will run after the state is rendered and the
  result attached to the DOM. Collect the return value when it's a function and
  use it as a cleanup before the next render or when the component is removed
  from the DOM. Cleanups are run in reverse order.

  For example:
  ```
  const Test = _$$(function Test() {
    const react = this._$$_react;
    react.count ??= 0;
    this._$$_post_render(
      () => console.log(`The count is ${react.count}`)
    );
    return `<p _$on=${{click: () => react.count++}}>
      ${"" + react.count}
    </p>`
  })
  ```

  If a post render fails, the component is cleaned up using the collected
  cleanups and unmounted and the fallback element is computed, similarly if a
  cleanup fails. Clean ups are always run, even if one of them fails.

  Post renders are reset between renders, and so are cleanups;

  An important note about post renders and cleanups and how to use them
  effectively:

  - _Cleanups_ are run asynchronously, all at the same time, and as soon as one
    fails the component looks for a fallback.

  - _Post renders_ are also run asynchronously, though if they are synchronous
    the order is preserved. A promise is made that is only resolved (or
    rejected) once they are all terminated, in whichever state. This enables for
    some powerful strategy: for instance, say you want to anymate an object and
    want to make the animation part of the life cycle. Then

    ```
    this._$$_post_renders(() => {
      return new Promise((resolve) => {
        requestAnimationFrame(resolve);
      })
    })
    ```

- `_$$_render_step`: return the current rendering phase (the return value is
  self explanatory);

- `_$$_stale`: stale object, can attach any property and access at any time;

- `_$$_react`: reactive wrapper around `_$$_stale`, this is a proxy that would
  memorize the latest version of the new element and ask for a re-render if the
  final modification is actually different (via `Object.is`) from the original
  state;

- `_$$_shared`: state visible from other components (via `_$$_find_shared`);

- `_$$_shared._$$_on_fail`: error boundary. When a component fails, the
  component looks for a parent that has this property and runs it, passing it
  the error. If it returns a node, replace the parent component with it,
  otherwise removes the parent.

  If not such parent is found, the failed component is simply removed.

Here is an example:

```
const DisplayCount = _$$(function(ref) {
	const react = this._$$_react;

	ref.react ??= react;
	react.count ??= 1;

	if (react.count === 10) {
		throw new Error("number too high");
	}
	return _$`<p>${this.count}</p>`;
})

function Counter() {
	this._$$_shared._$$_on_fail ??= () => _$`<p>FAILURE</p>`;
	const ref = {};

	return _$`
	<p _$on=${{click: () => ref.count++}}>
		Click to increment
	</p>
	${DisplayCount(ref)}
	`;
}
```

## router

The router is completely independent from the other two functions, and was
created solely for my own convenience. So it's very basic: you give it 3
functions (see jsdocs) and it gives back a function that does what you asked it
to do. It keep the browser history up to date as well (sorry, just look at the
jsdoc).

## Development and Production (spoiler.. it's the same)

Simple isn't it? Well yes, and the beauty of it is that you can just use it
everywhere, as every component and templated node is just.. a bunch of nodes,
with their own standalone callbacks, private properties and internal life
cycles.

It's also possible to use an extension in Chrome for debugging components.

As already mentioned, I wanted to make a build free module, so this framework is
always production ready!

When clicking on the extension icon, the framework will be changed so that it
sends signals to the extension, about nodes that are added and removed. This is
done lazily, so if you don't click the extension icon nothing really happens.

## Working with other libraries

Given its flexibility and modularity, it is in general safe to use jsPlus along
with other libraries, such as jQuery or React.

DOM manipulation should work must fine as far as you don't target comment nodes directly!

This approach makes jsPlus truly an embeddable framework, it can be loaded when
necessary and used to create a component at the developer's convenience.

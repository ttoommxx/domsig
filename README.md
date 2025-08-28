# jsPlus

An embeddable framework with minimal footprint and zero bloat. This framework is
"dump and play", meaning that you can import it straight from javascript and use
it in the browser, without the need of any build tool or assistant.

## Why I developed this framework

I started working with React knowing enough javascript to understand that
something was off. I understand the beauty of having a power house doing the
homework for you, but if you are earer to learn and use low level features of a
language React can slowly become... annoying. It's an amazing framework that
made the life of million of worker easier, but it's not necessary and it's not
what everyone needs and should be using. So I made a framework that would work
they way I need it to work.

Most notably, I needed:

- asynchronous components

- states defined in parents

- vanilla javascript

- no virtual DOM.

Before I delve deeper into explaining how to use this framework, let me give a
bit of background on how it came to be.

It actually all started from.. jQuery. Yep, jQuery. At work I was using React
but at home, you heard it, jQuery. Why you might wonder. Well, mostly because I
just wanted vanilla js, no build tools and an easy way of doing animation.

And to be fair, if you are working on a solo project, jQuery is actually
alright. But yeah, what is definitely lacking is templating. So this project
actually started as a templating plugin for jQuery, and with minimal
modifications it can still made into such!

## _$: template

This function is used for templaing. Use it for string templating with extra
objects, pretty straightforward. It supports 5 types of elements:

- Nodes:

```
_$`<div>${children_node}</div>`
```

- Objects for css styling

```
_$`<p _$css=${{color: "blue"}}>Hello world</p>`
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
_$`${fetch("list_of_toys").then(res => res.json()).then(toys => `<p>${toys.join(",")}</p>`)}
```

Promises get turned into HTMLElements which is substituted by the result of the
promise itself, templated.

It is possible to pass nested lists to the templating function `_$`, these will
just be rendered as if they were being passed directly. Moreover, falsy objects
are skipped, so remeber to convert your zeros to strings!

At the end, _$`...` returns a Node (a document fragment to be precise).

...continuing the story, with this template and jQuery you can actually,
unsurprisingly, get pretty far. But I would still not call this "dump and play",
setting up a website with these two tools requires quite a log of boiler plate.
Here comes the need for Reactivity.

## _$$: component

Virtual DOM is amazing, and complicated, and hard to deal with. Well, I didn't
need it, so I didn't try to make anything similar, simpler isn't it?

The function `_$$` passed through many iterations, but the core idea stayed the
same through different version: create "marker nodes", and whatever is in
between or inside is your component. So to update your component, wipe out
what's in it and add new nodes. Pretty straightforward, standard web dev
approach.

I initially set up the two nodes to be comments and had a top observer
triggering actions depending on their connected state, but this seemed a bit
slow and, more importantly, was pushing me further away from what I wanted to
have, which was a fully embeddable framework. So I just changed my framework to
use a custom element, with `connectedCallback` and `disconnectedCallback`
properties and place everything in it instead. Setting `display: contents` makes
it effectively invisible, so that the used does not necessarily know this
element exists at all. Pretty simple!

`_$$` decorates the "reactive" function, async or not. Here is a summary of what
it can do:

- decorate sync and async functions:

```
const AsyncFun = _$$(function () {
    const toys = await fetch("list_of_toys").then(res => res.json());

    return toys.join(",");
})
```

- use states

```
const StatefulFun = _$$(function(init_count) {
    this.count ??= init_count;
    return _$`<p>${"" + this.count}</p>`;
})
```

States can also be defined in parents via `_$$.state` and passed down to a
component as their context, in this case by calling

```
const my_state = _$$.state();
StatefulFun.call(my_state, 0);
```

- To re-render a component, simply call `state._$$_render()` and renders are
  batched within the same callback (or even more, if your async function has
  await points..);

States also come with differnt hooks:

- `state._$$_post_render`: run after a new render, synchronously. Every time
  it's set collected the value, which must be a function, and then runs them
  once after ther other. Collect the return value when it's a function and use
  it as a cleanup before the next render or when the component is removed from
  the DOM. Cleanups are run in reverse order.

  It is possible to cache post renders by using closure and references, here is
  an example:

  ```
  const Test = _$$(function Test() {
    this.count = (this.count ?? 0)+1; // increment each execution
    const init_count = this.count;
    this.cache_post_render ??= () => console.log(init_count);
    this._$$_post_render = this.cache_post_render;
  })
  ```

  If a post render fails, the component is cleaned up using the collected clean
  ups and unmounted and the fallback element is computed. Similarly if a clean
  up fails. Clean ups are always run, even if one of them fails. Post renders
  are reset between renders.

- `state._$$_shared`: getter for an object that is accessible from other states.
  See `_$$_find_shared` and `_$$_on_fail`;

- `state_$$_shared._$$_on_fail`: create a function error-boundary. When a
  subcomponent (or the component itself) throw an error, find the nearest parent
  with this property and run it. If the return value is async, await on it. Then
  if the return value is a node, substitute it with the component itself. If not
  `_$$_on_fail` is found, remove the current component.

- `state._$$_find_shared`: pass it a property key (string or Symbol) and find a
  parent shared state that has such key. If found, return it, otherwise return
  undefined.

- `state._$$_is_rendering`: return a numeral that indicates the state of
  rendering.

- `state._$$_component`: return the component associated with the state.

The delimiter is the context provided to both these two hooks, and so it is
possible to check if the component is still connected to the DOM, for example
when runnign `requestAnimationFrame`.

Here is a comprehensive example:

```
const DisplayCount = _$$(function() {
	this.count ??= 1;
	return _$`<p>${"" + this.count}</p>`;
})

function Counter() {
	const child_state = _$$.state();
	child_state.count = 0;
	const increment = () => {
		child_state.count += 1;
		child_state._$$_render();
	}
	return _$`
	<p _$on=${{click: increment}}>
		Click to increment
	</p>
	${DisplayCount.call(child_state)}
	`;
}
```

## router

The router is completely independent from the other two functions, and was
created solely for my own convenience. So it's pretty simple, you provide 3
functions to it (as per docs) and it gives back a function that does what you
asked it to, and updated the browser history appropriately (see jsdoc of the
function).

## Development and Production (spoiler.. it's the same)

Simple isn't it? Well yes, and the beauty of it is that you can just use it
everywhere, as every component and templated node is just.. a bunch of nodes,
with their own standalone callbacks for scheduling tear upa and down.

It's also possible to use an extension in Chrome for debugging components.

As already mentioned, I wanted to make a build free module, so this framework is
actually always production ready!

When clicking on the extension icon, the framework will be changed so that to
send signals to extension, about nodes that are added and removed. Well, this is
done lazily, and so there is no need to specify whether your extension is
production ready or not.

## Working with other libraries

Given its flexibility and modularity, it is in general safe to use jsPlus along
with other libraries, such as jQuery or React.

DOM manipulation should work must fine and can also target directly custom nodes
(`jsplus-promise` and `jsplus-component`) and nodes inside of them, just don't
style them!. This aspect makes jsPlus truly an embeddable framework, it can be
loaded when necessary, used to template and create a single component at the
developer's convenience.

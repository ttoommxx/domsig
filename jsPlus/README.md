# jsPlus

An embeddable framework with minimal footprint and zero bloat. This framework is
"dump and play", meaning that you can import it as a js module, and use it in
the browser, without the aid of package managers or build tools.

## Why I developed this framework

I started working with React knowing enough javascript to understand that
something was off. I understand the beauty of having a power house doing the
homework for you, but if you are aeger to learn and use low level features of a
language like javascript, React can slowly become... annoying. It's an amazing
framework that made life at work a million time easier, but it's not necessary
and it's not what everyone needs for any project. So I made a framework that
would work they way I need it to work.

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

You might wonder Why. Well, mostly because I just wanted vanilla js, no build
tools and an easy way of doing animation (which jQuery is great at, by the way).

To be fair, if you are working on a solo project, jQuery is actually alright.
But yeah, what is definitely lacking is templating. So this project actually
started as a templating plugin for jQuery, and with minimal modifications it can
still made into such!

## `_$` template

This function is used for templaing. Use it for string templating with extra
objects, pretty straightforward. It supports the following:

- Nodes (and signal, see later):

```
_$`<div>${node}</div>`
```

- CSS styling (and signals, see later)

```
_$`<p _$style=${{color: "blue"}}>Hello world</p>`
```

- Attributes (and signals, see later)

```
_$`<div _$a-id=${my_secret_id}>test</div>`
```

- Events

```
_$`<button _$on=${{click: () => console.log("ciao!")}}>Click me!</button>`
```

- References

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

It is possible to pass nested lists to the templating function `_$`, which will
be flattened and templated.

Falsy objects are skipped, so remeber to convert your zeros to strings!

The output of `_$` is just a Node element (a document fragment to be precise),
and as such it can be inserted anywhere.

...continuing the story, with this template and jQuery you can actually,
unsurprisingly, get pretty far. But I would still not call this "dump and play",
setting up a website with these two tools requires quite a lot of boiler plate.

Here comes the need for React-ivity.

## `_$$` component

Virtual DOM is amazing, and complicated, and hard to deal with. Well, I didn't
need it, so I didn't try to make anything similar, simpler isn't it?

The function `_$$` passed through many (many many) iterations, but the core idea
stayed the same throughout each version: create a "component" (marker nodes /
parent custom element), and whatever is in between or inside is the result of
rendering such component. Pretty straightforward, standard web stuff, nothing
new.

I initially set up the two nodes to be comments and had a top observer
triggering actions depending on their connected state, but this seemed a bit
slow and, more importantly, was pushing me further away from what I wanted to
have, which was a fully embeddable framework.

So I just changed my framework to use a custom element, with `connectedCallback`
and `disconnectedCallback` properties and place everything in it instead.
Setting `display: contents` makes it effectively invisible, so that the user
does not necessarily know this element exists at all. Pretty simple! These
elements can still be styled and changed, so they can actually, technically, be
used as a node itself with a different CSS styling.

`_$$` decorates the "reactive" function, async or not. "this" of the decorated
function is the API to the framework.

### Hooks

States come with a few hooks, that can be accessed as properties of the "this"
context of the decorated function:

- `component` (getter): return the top level custom html element.

```
const BeautifulComponent = _$$(function() {
	const component = this.component;
	component.style.display = "block";
	component.style.backgroundColor = "pink";
	return _$`<p>This looks very nice</p>`;
})
```

- `renderStep` (getter): return the name of the render step the component is
  currently at.

- `shared` (getter): return a shared object, meaning an object visible from
  children.

- `shared._$$_on_fail` (to be set): error boundary. When a component fails, it
  looks for a parent that has on fail set and runs it, passing it the error. The
  return value will replace such component.

If not such parent is found, the failed component is simply removed.

Here is an example:

```
const DisplayCount = _$$(function(ref) {
	const count = this.signal({
		fun: (c) => {
			if (c === 10) throw new Error("big number");
			return c+1;
		},
		init: 0
	});

	return _$`<p _$on=${{click: () => count.set()}}>${count}</p>`;
})

function Counter() {
	this.shared._$$_on_fail ??= () => _$`<p>FAILURE</p>`;

	return _$`<div>${DisplayCount(ref)}</div>`;
}
```

- `findShared` (method): pass it a key, such as a symbol or string, to find
  shared element attached to `shared` of top level components.

```
const Test = _$$(function Test() {
	this.shared.run_me = () => console.log("hello");
	return _$`<p>${sub()}</p>`;
})

const sub = _$$(function () {
	this.findShared("run_me")();
})
```

- `postRender` (method): run after a render, synchronously. Call it with a
  function, which is collected and will run after the state is rendered and the
  result attached to the DOM. Collect the return value when it's a function and
  use it as a cleanup before the next render or when the component is removed
  from the DOM. Cleanups are run in reverse order.

For example:

```
const Test = _$$(function Test() {
	let count = 0;
	this.postRender(
		() => console.log(`The count is ${count}`)
	);
	return `<button _$on=${{click: () => count++}}>
		Click me
	</button>`
})
```

If a post render fails, the component is cleaned up using the collected cleanups
and unmounted and the fallback element is computed, similarly if a cleanup
fails. Clean ups are always run, even if one of them fails.

### Signals

There is one more method that can be accessed via the components APIs:

- `signal` (method): create a signal.

Signals are the main way to implement fine grained reactivity within this
framework. First, it must be called with some of these arguments:

- `fun`: function (sync or async) which accepts the same amount of arguments as
  `signals`, with the exception of when `signals` is empty, in this case it is
  possible to pass a 1 argument function. This function is defaulted to the
  identity function,

- `init`: initial value, do not pass it a promise (it will throw an error),

- `equal`: function to compare two values, it defaults to
  `(a,b) => Object.is(a,b)`. The first variable will always be set to be a new
  value (this bit can be used to make semaphore signals!),

- `wait`: boolean, if set to yes it returns a promise that resovles in the
  signal when `fun` has finished running. It only makes sense when `fun` is
  async or returns a promise,

- `signals`: a list of signals. When empty we talk about "root" signals, when
  non empty "dependent" signals.

Each signal object offers the following properties:

- `get` (getter): return the currently held value,

- `len` (getter): return the number of signals it depends on (0 for root
  signals),

- `set` (method): call it to run the signal. If "root" signal, you can pass it a
  value which will be placed in place of `init`,

- `del` (method): remove the signal entirely.

### How do signals work

When first creating a signal, the signal will run `fun` immediately. If there
are signals dependent, they will be getted and their result passed to `fun`,
else the currently held value will be passed to `fun`.

```
_$$(function() {
	const sig = this.signal({fun: (c) => ++c, init: 0});
	const sig_dep = this.signal({fun: (v) => console.log(v)}, sig);
})
```

every time `sig` runs, the current value will become the next number.

If the result is a promise, it will be awaited. So when first setting up a
signal in your component, it is possible to set `wait` to true to wait until
completion, for example:

```
const v = await this.signal({fun: () => fetch("/abc), wait: true});
console.log(v.get);
```

After the signal has run, it checks the currently held result with the new one.
If the result is different, it updates it and you will be able to read it by
calling `signal.get`. Moreover, it looks at the depending signals and sets them.
In the above example, it will print on console a number.

Signals can be used alongside `_$`:

- `_$style`: when passing it a signal that returns an object, that object will
  be used to style the element;

```
const sig = this.signal({fun: () => ({display: "none"})});
const elem = _$`<div _$style=${sig}>bye bye</div>`;
```

- `_$a-{}`: similarly to style, but need to return a string;

- as a node element: every time the signal is reset, bust the previous nodes and
  recreate new ones:

```
const Test = _$$(function() {
	return _$`<p>ciao ciao</p>`;
})
const sig = this.signal({fun: () => Test()});
const elem = _$`<div>${sig}</div>`;
```

### Signal propagation

It is possible to propagate signals through components without the need of
busting the previous one. Signals can access arguments by setting the number of
the argument as the signal itself:

```
const Parent = _$$(function() {
	const sig = this.signal({fun: (c) => ++c, init: 0});
	return _$`
	<button _$on=${{click: () => sig.set()}}>${Child(sig)}</button>
	`
});

const Child = _$$(function(c) {
	const sig = this.signal({fun: (v) => v*10}, 0); // access 0th arg
	return _$`<p>${sig}</p>`
})
```

Needless to say, trust your children! Every time you create a component that is
meant to be used by other components, be sure to write the arguments correctly
via signals, so that its execution ca be highly optimized.

## router

The router is completely independent from the other two functions, and was
created solely for my own convenience. It is very basic: you give it 3 functions
(see jsdocs) and it gives back a function that does what you asked it to do. It
keep the browser history up to date as well (sorry, just look at the description
in jsdoc).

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

DOM manipulation works just fine, you can freely remove and add nodes, just
don't target comment nodes directly! Also, you would have to deal with
concurrency between your own DOM manipulation and the framework life cycle
yourself.

This approach makes jsPlus truly an embeddable framework, it can be loaded when
necessary and used to create a component at the developer's convenience.

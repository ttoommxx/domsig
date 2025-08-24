// DEBUGGING TOOLS

const METADATA = Symbol("Metadata");

let _IS_DEBUG_OPEN = false;
let _DEBUG_COUNT = 0;
/**
 * Main function used to communicate to the extension
 *
 * @param {Node} node node the event originates from
 * @param {string} action action to pass, the supported ones are: add, delete, update
 * @param {Object} extra extra dictionary to unwrap
 */
function DEBUG_send(node, action, extra) {
	if (_IS_DEBUG_OPEN) {
		node[METADATA].id ??= _DEBUG_COUNT++;
		Object.assign(node[METADATA], extra);

		const origin_node = action === "remove" ? document : node;
		if (origin_node.isConnected) {
			origin_node.dispatchEvent(
				new CustomEvent("_$_dom_info", {
					detail: { action, ...node[METADATA] },
					bubbles: true,
					composed: true, // so that it can cross shadown dom and get to document
				}),
			);
		}
	}
}

// when receiving a request from the extension, send over every node present
document.addEventListener("_$_handshake", function ({ detail: { action } }) {
	if (action === "exists") {
		_log("log", "debug", "Handshake from extension received");
		// setup the document and send signal to the content.js
		_IS_DEBUG_OPEN = true;
		document[METADATA] = { node_type: "setup" };
		DEBUG_send(document, "add");
		_IS_DEBUG_OPEN = false;
	} else if (action === "open" && !_IS_DEBUG_OPEN) {
		_log("debug", "debug", "Opening debug");
		// send a snapshot of the current DOM if the debugging is still closed
		_IS_DEBUG_OPEN = true;
		const node_iterator = document.createNodeIterator(document);
		let node = node_iterator.nextNode(); // skip document
		while ((node = node_iterator.nextNode())) {
			if (node[METADATA]) {
				DEBUG_send(node, "add");
			}
		}
		// keep the debug open!
	}
});

// HTML CUSTOM ELEMENTS

const ONCONNECT = Symbol("On Connect");
const ONDISCONNECT = Symbol("On Disconnect");
const STATE = Symbol("State");

class jsPlusPromise extends HTMLElement {
	constructor(promise) {
		super();
		this.style.setProperty("display", "none", "important");
		this.setAttribute("role", "none");

		this[METADATA] = { node_type: "promise" };
		this[ONCONNECT] = async function () {
			this[ONCONNECT] = noop;
			try {
				const res = await promise;
				this.replaceWith(res instanceof Node ? res : _$`${res}`);
			} catch (e) {
				_log("error", "promise", e);
				this.remove();
			}
		};
	}

	connectedCallback() {
		DEBUG_send(this, "add");
		this[ONCONNECT]();
	}

	disconnectedCallback() {
		DEBUG_send(this, "remove");
	}
}
customElements.define("jsplus-promise", jsPlusPromise);

class jsPlusComponent extends HTMLElement {
	constructor(fun_name, state) {
		super();
		this.style.setProperty("display", "contents", "important");
		this.setAttribute("role", "none");

		// add metadata and callbacks to component
		this[METADATA] = { node_type: "component", name: fun_name };
		this[STATE] = state;
		this[ONCONNECT] = function () {
			this[ONCONNECT] = noop;
			this[STATE]._$$_render();
		};
		this[ONDISCONNECT] = noop;
	}

	connectedCallback() {
		DEBUG_send(this, "add");
		this[ONCONNECT]();
	}

	disconnectedCallback() {
		DEBUG_send(this, "remove");
		this[ONDISCONNECT]();
	}
}
customElements.define("jsplus-component", jsPlusComponent);

// TEMPLATING FUNCTION

/**
 * Custom templating engine. Plain text gets converted to a list of Nodes and falsy objects are skipped.
 * You can also pass promises, these will be rendered using this template once the element is attached to the DOM.
 *
 * @param {Array<string>} strings
 * @param  {...any} values
 * @returns {Node}
 */
function _$(strings, ...values) {
	// initialise templating classes
	const templates = TEMPLATES.concat(_$.templates).map((t) => new t());

	// strings are added as-is
	let string_template = "";
	for (let i = 0; i < values.length; i++) {
		string_template += strings[i];
		// flatten the array if nested and filter out falsy values
		[values[i]]
			.flat(Infinity)
			.forEach((value) => {
				if (value) {
					for (const templ of templates) {
						if (templ.is(value, string_template)) {
							value = templ.read(value, string_template);
							break;
						}
					}
					string_template += value.toString();
				}
			});
	}
	string_template += strings[strings.length - 1];

	const prop_root = document.createElement("template");
	prop_root.innerHTML = string_template.trim();
	const fragment = prop_root.content;

	// attach DOM related objects to the newly created template
	templates.forEach((templ) => templ.write(fragment));

	return fragment;
}

// templating types

class _$_proc_node {
	queue = [];
	is(value) {
		return value instanceof Node || _$.is_promise(value);
	}
	read(value) {
		const new_node = _$.is_promise(value)
			? new jsPlusPromise(value)
			: value;
		this.queue.push(new_node);
		return `<template _$node="${this.queue.length - 1}"></template>`;
	}
	write(prop_root) {
		if (this.queue.length) {
			prop_root
				.querySelectorAll("[_\\$node]")
				.forEach((elem) => {
					const n = elem.getAttribute("_$node");
					elem.replaceWith(this.queue[n]);
				});
		}
	}
}

class _$_proc_events {
	queue = [];
	is(value, prev_t) {
		return typeof value === "object" &&
			typeof prev_t === "string" &&
			prev_t.match(/_\$on\s*=\s*$/);
	}
	read(value) {
		this.queue.push(value);
		return `"${this.queue.length - 1}"`;
	}
	write(prop_root) {
		if (this.queue.length) {
			prop_root
				.querySelectorAll("[_\\$on]")
				.forEach((elem) => {
					const n = elem.getAttribute("_$on");
					const events = this.queue[n];
					for (const e_type in events) {
						elem.addEventListener(e_type, events[e_type]);
					}
					elem.removeAttribute("_$on");
				});
		}
	}
}

class _$_proc_css {
	queue = [];
	is(value, prev_t) {
		return typeof value === "object" &&
			typeof prev_t === "string" &&
			prev_t.match(/_\$css\s*=\s*$/);
	}
	read(value) {
		this.queue.push(value);
		return `"${this.queue.length - 1}"`;
	}
	write(prop_root) {
		if (this.queue.length) {
			prop_root
				.querySelectorAll("[_\\$css]")
				.forEach((elem) => {
					const n = elem.getAttribute("_$css");
					const style_obj = this.queue[n];
					Object.assign(elem.style, style_obj);
					elem.removeAttribute("_$css");
				});
		}
	}
}

class _$_proc_ref {
	queue = [];
	is(value, prev_t) {
		return typeof value === "object" &&
			typeof prev_t === "string" &&
			prev_t.match(/_\$ref\s*=\s*$/);
	}
	read(value) {
		this.queue.push(value);
		return `"${this.queue.length - 1}"`;
	}
	write(prop_root) {
		if (this.queue.length) {
			prop_root
				.querySelectorAll("[_\\$ref]")
				.forEach((elem) => {
					const n = elem.getAttribute("_$ref");
					const ref_obj = this.queue[n];
					ref_obj.get = elem;
					elem.removeAttribute("_$ref");
				});
		}
	}
}

const TEMPLATES = [
	_$_proc_node,
	_$_proc_events,
	_$_proc_css,
	_$_proc_ref,
];

seal_property(_$, "templates", []);

// COMPONENT WRAPPER

const IS_RENDERING = Symbol("Is Rendering");
const POST_RENDERS = Symbol("Post Render");

/**
 * This function is a decorator that allows creating stateful components in vanilla js.
 * Use "this" to access the state and call the special property this._$$_render to trigger a rerender.
 * You can attach callbacks by setting this._$$_post_render as many times as you want.
 * These callbacks run after the component has been rendered.
 * You can also attach this._$$_on_fail to run a fallback function when the component fails rendereing.
 * In this case, the return value of this._$$_on_fail will be used instead.
 * Use _$$_find_state to find a property in a parent by passing its key, for example a symbol.
 * Use _$$_is_rendering to check if the component is rendering. This is particularly useful when the component is asynchronous, as the rendering might happen on different callstacks.
 *
 * @example
 * 	const Counter = _$$(function () {
 * 		this.count ??= 0;
 * 		this._$$_post_render = () => alert("updated!");
 * 		const increment = () => {
 * 			this.count++;
 * 			this._$$_render();
 * 		}
 * 		return _$`
 * 		<p _$on=${{click: increment}}>
 * 			Click to increment
 * 		</p>
 * 		<p>${"" + this.count}</p>
 * 		`;
 * 	});
 *
 * @example
 * 	const DisplayCount = _$$(function() {
 * 		this.count ??= 1;
 * 		return _$`<p>${"" + this.count}</p>`;
 * 	})
 *
 * 	function Counter() {
 * 		const child_state = _$$.state();
 * 		child_state.count = 0;
 * 		const increment = () => {
 * 			child_state.count += 1;
 * 			child_state._$$_render();
 * 		}
 * 		return _$`
 * 		<p _$on=${{click: increment}}>
 * 			Click to increment
 * 		</p>
 * 		${DisplayCount.call(child_state)}
 * 		`;
 * 	}
 *
 * @param {function(...any)} fun any function (even async).
 * Promises according to _$.promise will be awaited, and non-nullish elements inserted.
 * @returns {function(...any)} the function decorated to enable states.
 * Call with context _$$.state() to define a state from parent.
 */
function _$$(fun) {
	if (typeof fun !== "function") {
		throw new Error("_$$ needs to decorate a function");
	}
	const fun_name = fun.name || "*";

	function wrapper(...args) {
		// create a state if it's not already set as context, and then initialise it
		const state = this instanceof _$$ ? this : _$$.state();
		const component = new jsPlusComponent(fun_name, state);
		const og_fun = fun.bind(state, ...args);

		init_state(state, component, og_fun);

		return component;
	}
	return wrapper;
}

/**
 * Render the new component, does the following, in order:
 * - cleanup, if any fail do as much as you can and then throw
 * - render the new component and place it in the children
 * - run post render and collect the cleanups
 *
 * @param {jsPlusComponent} component
 * @param {_$$} state
 * @param {function(): any} og_fun calls the original function with its context set to state and its original arguments
 */
async function render(component, state, og_fun) {
	// run cleanups
	component[ONDISCONNECT]();

	// render phase
	let exec_time = performance.now();
	let new_render = og_fun();
	if (_$.is_promise(new_render)) {
		new_render = await new_render; // ONLY AWAIT POINT!
	}
	exec_time = performance.now() - exec_time;
	component.replaceChildren(...null_array(new_render));
	DEBUG_send(component, "update", { exec_time });

	// run post renders
	run_post_render(component, state);

	// if no error reset is_rendering
	state[IS_RENDERING] = false;
}

/**
 * Run disconnect from previous render and run_post_render actions.
 *
 * @param {jsPlusComponent} component
 * @param {_$$} state
 */
function run_post_render(component, state) {
	const tear_downs = [];

	// create new cleanup function
	component[ONDISCONNECT] = function () {
		component[ONDISCONNECT] = noop; // reset disconnect

		let is_err = false;
		tear_downs.forEach((tear_down) => {
			try {
				tear_down.call(component);
			} catch (e) {
				_log("error", "clean-up", e);
				is_err = true;
			}
		});
		if (is_err) {
			throw new Error("Cleanup failed");
		}
	};

	// run post renders and update teardowns, if error stop!
	for (const tear_up of state[POST_RENDERS]) {
		const res = tear_up.call(component);
		if (typeof res === "function") {
			tear_downs.unshift(res);
		}
	}
	state[POST_RENDERS] = []; // reset post renders
}

/**
 * Replace component with fallback element.
 *
 * @param {Node} component current component
 * @param {_$$} state state associated with the component
 */
async function replace_fallback(component, state) {
	let fallback;
	try {
		fallback = state._$$_on_fail?.call(component);
		if (_$.is_promise(fallback)) {
			fallback = await fallback;
		}
	} catch (e) {
		_log("error", "fallback-component", e);
		fallback = null;
	}
	component.replaceWith(...null_array(fallback));
}

/**
 * Schedule render of the component. The function is asynchronous to await on async components and do state batching.
 * The batching is done via microqueue. If the render fails, a fallback component is used instead.
 */
async function schedule_render(state, component, og_fun) {
	if (!state[IS_RENDERING]) {
		state[IS_RENDERING] = true;
		// yield control back to the event loop and batch state updates
		await Promise.resolve();
		try {
			await render(component, state, og_fun);
		} catch (e) {
			_log("error", "rendering", e);
			await replace_fallback(component, state);
		}
	}
}

/**
 * Given a node and an identifier, such as a string or a symbol, find the closest parent whose state has such symbol.
 *
 * @param {Node} node node element
 * @param {Symbol | string} sym symbol or string to find
 * @returns {any} the property of the state if found otherwise undefined
 */
function find_state(node, sym) {
	while ((node = node.parentNode)) {
		if (
			node instanceof jsPlusComponent &&
			Object.hasOwn(node[STATE], sym)
		) {
			return node[STATE][sym];
		}
	}
}

seal_property(_$$, "state", function (state = {}) {
	return Object.setPrototypeOf(state, _$$.prototype);
});

/**
 * Initialize a state. Most notably, it has the following public properties:
 * - _$$_render: render new component
 * - _$$_find_state: find property of parent state
 * - _$$_post_render: register handler to run after rendering
 * - _$$_on_fail: run on fail to get a fallback element or something else
 * - _$$_is_rendering: getter to show if the component is rendering
 *
 * and the following private properties
 * - POST_RENDERS: collect all post renders into a list
 * - IS_RENDERING: true or false depending whether the component has finished rendering or not
 * The private properties are added at creation time.
 *
 * @param {_$$} state
 * @param {jsPlusComponent} component
 * @param {function(...any): any} og_fun original function, bound to state as context and its arguments
 */
function init_state(state, component, og_fun) {
	// RENDER
	seal_property(
		state,
		"_$$_render",
		() => schedule_render(state, component, og_fun),
	);
	// FIND STATE
	seal_property(state, "_$$_find_state", (sym) => find_state(component, sym));
	// POST RENDER
	state[POST_RENDERS] = [];
	Object.defineProperty(state, "_$$_post_render", {
		set(fun) {
			if (typeof fun !== "function") {
				throw new Error("post render needs to be a function");
			}
			state[POST_RENDERS].push(fun);
		},
		enumerable: false,
		configurable: false,
	});
	// ON FAIL is NOT initialized, it's up to the user to set it or not
	// IS RENDERING
	state[IS_RENDERING] = false;
	Object.defineProperty(state, "_$$_is_rendering", {
		get() {
			return state[IS_RENDERING];
		},
		enumerable: false,
		configurable: false,
	});
}

// ROUTER

/**
 * Use the router as a decorator to your page opener. It will manage the browser history automatically.
 * Moreover, you can pass a new parameter to your page opener called call_type and override the history by setting it to "replace"
 * When call_type === "restore" (restore the page, say after a reload), the router would run get_page() (or read from the url).
 * In this case, page will be used if get_page is falsy.
 *
 * @template W
 * @param {Object} props
 * @param {function(W)} props.serve_page function that opens the pages
 * @param {function(Object | string): W} props.get_page pass popstate event or "restore" and get the current page - read the url pathname if left undefined
 * @param {function(W): [Object, string | URL | null]} props.put_page put a new page in the browser - argument of serve_page if left undefined
 * @returns {function(W, string)}
 */
function router({
	serve_page,
	get_page = () => globalThis.location.pathname,
	put_page = (page) => [{}, page],
}) {
	_log("debug", "router", "Using jsPlus router");

	globalThis.addEventListener("popstate", (event) => {
		serve_page(get_page(event));
	});

	return (page, call_type) => {
		setTimeout(() => {
			if (call_type === "restore") {
				page = get_page("restore") || page;
			}
			const [page_state, url] = put_page(page);
			if (call_type === "replace") {
				history.replaceState(page_state, "", url);
			} else {
				history.pushState(page_state, "", url);
			}
			serve_page(page);
		});
	};
}

// MISC

_$.is_promise = function (obj) {
	return obj instanceof Promise;
};

function _log(type, source, ...messages) {
	console[type](`jsPlus ${source}:`, ...messages);
}

function seal_property(obj, name, val) {
	Object.defineProperty(obj, name, {
		value: val,
		enumerable: false,
		configurable: false,
		writable: false,
	});
}

function noop() {}

function null_array(elem) {
	return elem != null ? [elem] : [];
}

const INFO = {
	VERSION: 7,
	START_TIME: new Date(),
	FUNCTIONS: ["_$", "_$$", "router"],
	IMMUTABLE_PROPERTIES: ["_$$.state", "_$.templates"],
	MUTABLE_PROPERTIES: ["_$.is_promise"],
};

// EXPORT

export { _$, _$$, INFO, router };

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

		const origin_node = action === "remove" ? document : node;
		origin_node.dispatchEvent(
			new CustomEvent("_$_dom_info", {
				detail: { action, ...node[METADATA], ...extra },
				bubbles: true,
				composed: true, // so that it can cross shadown dom and get to document
			}),
		);
	}
}

// when receiving a request from the extension, send over every node present
document.addEventListener("_$_handshake", function ({ detail: { action } }) {
	if (action === "exists") {
		console.log("Handshake from extension received");
		// setup the document and send signal to the content.js
		_IS_DEBUG_OPEN = true;
		document[METADATA] = { node_type: "setup" };
		DEBUG_send(document, "add");
		_IS_DEBUG_OPEN = false;
	} else if (action === "open" && !_IS_DEBUG_OPEN) {
		console.debug("Opening debug");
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

// HTML ELEMENTS

const ONCONNECT = Symbol("OnConnect");

class jsPlusPromise extends HTMLElement {
	constructor(promise) {
		super();
		this.style.setProperty("display", "none", "important");

		this[METADATA] = { node_type: "promise" };
		this[ONCONNECT] = async function () {
			try {
				const res = await promise;
				this.replaceWith(res instanceof Node ? res : _$`${res}`);
			} catch (err) {
				console.error(err);
				DEBUG_send(this, "update", {
					err: { name: err.name, message: err.message },
				});
			}
		};
	}

	connectedCallback() {
		DEBUG_send(this, "add");
		this[ONCONNECT]();
		this[ONCONNECT] = noop; // reset it
	}

	disconnectedCallback() {
		DEBUG_send(this, "remove");
	}
}
customElements.define("jsplus-promise", jsPlusPromise);

const STATE = Symbol("State");
const ONDISCONNECT = Symbol("OnDisconnect");

class jsPlusComponent extends HTMLElement {
	constructor(fun_name, state) {
		super();
		this.style.setProperty("display", "contents", "important");
		this.setAttribute("role", "none");

		// add metadata and callbacks to component
		this[METADATA] = { node_type: "component", name: fun_name };
		this[STATE] = state;
		this[ONDISCONNECT] = noop;
	}

	connectedCallback() {
		DEBUG_send(this, "add");
		this[STATE]._$$_render(); // when connecting just render the state!
	}

	disconnectedCallback() {
		DEBUG_send(this, "remove");
		this[ONDISCONNECT]();
		this[ONDISCONNECT] = noop;
	}
}
customElements.define("jsplus-component", jsPlusComponent);

// MODULE UTILS

function seal_property(obj, name, val) {
	Object.defineProperty(obj, name, {
		value: val,
		enumerable: false,
		configurable: false,
		writable: false,
	});
}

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
	constructor() {
		this.queue = [];
	}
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
	constructor() {
		this.queue = [];
	}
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
	constructor() {
		this.queue = [];
	}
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
	constructor() {
		this.queue = [];
	}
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

/**
 * This function is a decorator that allows creating stateful components in vanilla js.
 * Use "this" to access the state and call the special property this._$$_render to trigger a rerender.
 * You can attach callbacks by setting this._$$_post_render as many times as you want.
 * These callbacks run after the component has been rendered.
 * You can also attach this._$$_on_fail to run a fallback function when the component fails rendereing.
 * In this case, the return value of this._$$_on_fail will be used instead.
 * Use _$$_find_state to find a property in a parent by passing its key, for example a symbol.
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

	function wrapper(...args) {
		// state can be passed as context, if now create a new one
		const state = this instanceof _$$ ? this : _$$.state();
		let is_rendering = false;

		async function schedule_render() {
			if (!is_rendering) {
				is_rendering = true;
				// yield control back to the event loop and batch state updates
				await Promise.resolve();

				// START render phase
				let new_render, err, exec_time = performance.now();
				try {
					new_render = fun.call(state, ...args);
					if (_$.is_promise(new_render)) {
						new_render = await new_render;
					}
				} catch (error) {
					console.error(error);
					err = { name: error.name, message: error.message };
					new_render = state._$$_on_fail.call(component);
				}
				exec_time = performance.now() - exec_time;
				// END render phase
				state._$$_on_fail = noop; // always reset on fail, even when no errors

				component.replaceChildren(new_render ?? "");

				// if removed don't run post render operations
				if (component.isConnected) {
					DEBUG_send(component, "update", { err, exec_time });
					post_render(component, state);
				}

				// reset post render
				state[POST_RENDERS] = [];
				is_rendering = false;
			}
		}

		const component = new jsPlusComponent(fun.name || "*", state);

		// initiliase the state
		init_state(state, component, schedule_render);

		return component;
	}
	return wrapper;
}

// state utils

const POST_RENDERS = Symbol("post render");

/**
 * Given a node and an identifier, such as a string or a symbol, find the closest parent whose state has such symbol.
 *
 * @param {Node} node node element
 * @param {Symbol | string} sym symbol or string to find
 * @returns {any} the state if found otherwise undefined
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

function post_render(component, state) {
	// run cleanups
	component[ONDISCONNECT]();

	// post render
	const tear_downs = state[POST_RENDERS]
		.map((fun) => fun.call(component)) // set context to component in post render
		.filter((res) => typeof res === "function") // ignore non function results
		.reverse(); // revert! last post render, first clean up

	// update disconnect
	component[ONDISCONNECT] = () => tear_downs.forEach((fun) => fun());
}

seal_property(_$$, "state", function (init_obj = {}) {
	init_obj._$$_on_fail = noop;

	init_obj._$$_render = null;
	init_obj._$$_find_state = null;
	init_obj._$$_post_render = null;
	init_obj[POST_RENDERS] = [];

	return Object.setPrototypeOf(init_obj, _$$.prototype);
});

function init_state(state, component, schedule_render) {
	// rendered
	seal_property(state, "_$$_render", schedule_render);
	// find state
	seal_property(state, "_$$_find_state", (sym) => find_state(component, sym));
	// post render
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
	console.debug("Using jsPlus router");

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

function noop() {}

const INFO = {
	VERSION: 7,
	START_TIME: new Date(),
	FUNCTIONS: ["_$", "_$$", "router"],
	IMMUTABLE_PROPERTIES: ["_$$.state", "_$.templates"],
	MUTABLE_PROPERTIES: ["_$.is_promise"],
};

// EXPORT

export { _$, _$$, INFO, router };

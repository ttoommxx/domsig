const _TOKEN = Symbol("token");

////////////////////////////////////////////////// DEBUGGING TOOLS

const METADATA = new WeakMap();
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
		const metadata = METADATA.get(node);
		metadata.id ??= _DEBUG_COUNT++;
		Object.assign(metadata, extra);

		const origin_node = action === "remove" ? document : node;
		origin_node.dispatchEvent(
			new CustomEvent("_$_dom_info", {
				detail: { action, ...metadata },
				bubbles: true,
				composed: true, // so that it can cross shadown dom and get to document
			}),
		);
	}
}

// when receiving a request from the extension, send over every node present
document.addEventListener("_$_handshake", function ({ detail: { action } }) {
	if (action === "exists") {
		_log("log", "debug", "Handshake from extension received");
		// setup the document and send signal to the content.js
		_IS_DEBUG_OPEN = true;
		METADATA.set(document, { node_type: "setup" });
		DEBUG_send(document, "add");
		_IS_DEBUG_OPEN = false;
	} else if (action === "open" && !_IS_DEBUG_OPEN) {
		_log("debug", "debug", "Opening debug");
		// send a snapshot of the current DOM if the debugging is still closed
		_IS_DEBUG_OPEN = true;
		const node_iterator = document.createNodeIterator(document);
		let node = node_iterator.nextNode(); // skip document
		while ((node = node_iterator.nextNode())) {
			if (METADATA.has(node)) {
				DEBUG_send(node, "add");
			}
		}
		// keep the debug open!
	}
});

////////////////////////////////////////////////// TEMPLATING FUNCTION

class jsPlusPromise extends HTMLElement {
	#onconnect;

	constructor(promise) {
		super();
		this.style.setProperty("display", "none", "important");
		this.setAttribute("role", "none");

		METADATA.set(this, { node_type: "promise" });
		this.#onconnect = async function () {
			this.#onconnect = noop;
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
		this.#onconnect();
	}

	disconnectedCallback() {
		DEBUG_send(this, "remove");
	}
}
customElements.define("jsplus-promise", jsPlusPromise);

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

_$.templates = [];

////////////////////////////////////////////////// COMPONENT

class jsPlusComponent extends HTMLElement {
	#onconnect;
	#ondisconnect;

	constructor(fun, args) {
		super();
		this.style.setProperty("display", "contents", "important");
		this.setAttribute("role", "none");

		METADATA.set(this, { node_type: "component", name: fun.name });

		const state = new State(fun, args, this);

		this.#ondisconnect = function () {
			state._$$_render(_TOKEN);
		};
		this.#onconnect = function () {
			this.#onconnect = noop;
			state._$$_render();
		};
	}

	connectedCallback() {
		DEBUG_send(this, "add");
		this.#onconnect();
	}

	disconnectedCallback() {
		DEBUG_send(this, "remove");
		this.#ondisconnect(); // it's already bound to the state
	}
}
customElements.define("jsplus-component", jsPlusComponent);

/**
 * This function is a decorator that allows creating stateful components in vanilla js.
 * Use "this" to access the state and call the special property this._$$_render to trigger a rerender.
 * You can attach callbacks by setting this._$$_post_render as many times as you want.
 * These callbacks run after the component has been rendered.
 * Access shared states via this._$$_shared
 * You can also attach this._$$_shared._$$_on_fail as a function to the shared state to register a fallback when the component fails rendereing.
 * In this case, the return value of _$$_on_fail will be used instead.
 * Use _$$_find_shared to find a shared property in a parent element, for example a symbol.
 * Use _$$_is_rendering to check if the component is rendering.
 * This is particularly useful when the component is asynchronous, as the rendering might happen on different callstacks.
 * Run _$$_component to access the jsPlusComponent element holding the result of rendering.
 *
 * @example
 * 	const Counter = _$$(function () {
 * 		const react = this._$$_react;
 *
 * 		react.count ??= 0;
 * 		this._$$_post_render = () => alert("updated!");

* 		return _$`
 * 		<p _$on=${{click: () => react.count++}}>
 * 			Click to increment
 * 		</p>
 * 		<p>${"" + react.count}</p>
 * 		`;
 * 	});
 *
 * @example
 * 	const DisplayCount = _$$(function(ref) {
 * 		const react = this._$$_react;

* 		ref.react ??= react;
 * 		react.count ??= 1;
 *
 * 		if (react.count === 10) {
 * 			throw new Error("number too high");
 * 		}
 * 		return _$`<p>${this.count}</p>`;
 * 	})
 *
 * 	function Counter() {
 * 		this._$$_shared._$$_on_fail ??= () => _$`<p>FAILURE</p>`;
 * 		const ref = {};
 *
 * 		return _$`
 * 		<p _$on=${{click: () => ref.count++)}}>
 * 			Click to increment
 * 		</p>
 * 		${DisplayCount(ref)}
 * 		`;
 * 	}
 *
 * @param {function(...any)} fun any function (even async).
 * Promises according to _$.promise will be awaited, and non-nullish elements inserted.
 * @returns {function(...any)} the function decorated to enable states.
 * Call with context _$$.state() to define a state from parent.
 */
function _$$(fun) {
	if (fun === _TOKEN) {
		return; // this is so that the test state instanceof _$$ passes
	}
	if (typeof fun !== "function") {
		throw new Error("_$$ needs to decorate a function");
	}

	return function (...args) {
		return new jsPlusComponent(fun, args);
	};
}

class State extends _$$ {
	// main objects
	_$$_component;
	#fun;
	// render internals
	#cleanups = [];
	#post_renders = [];
	#internal = { render_step: 0, queue_render: false };
	// states objects
	_$$_stale = {};
	_$$_shared = {};
	#tmp_obj = {};
	_$$_react;

	constructor(fun, args, component) {
		super(_TOKEN);

		SHARED.set(component, this._$$_shared);

		this.#fun = fun.bind(this, ...args);
		this._$$_component = component;
		this._$$_react = new Proxy(this._$$_stale, {
			set: (shared, key, value) => {
				this.#tmp_obj[key] = value;
				this.#resolve_state(); // it's async
				return true;
			},
			get: (shared, key) => {
				return key in this.#tmp_obj ? this.#tmp_obj[key] : shared[key];
			},
			deleteProperty: (shared, key) => {
				delete this.#tmp_obj[key];
				return true;
			},
		});

		Object.freeze(this);
	}

	/**
	 * Schedule render of the component. The function is asynchronous to await on async components and do state batching.
	 * The batching is done via microqueue. If the render fails, a fallback component is used instead.
	 */
	async _$$_render(token) {
		// the case when the component disconnects
		if (token === _TOKEN) {
			this.#run_cleanup();
			return;
		}

		if (this.#internal.render_step === 0) {
			try {
				await this.#render();
				if (this.#internal.queue_render) {
					this.#internal.queue_render = false;
					this._$$_render();
				}
			} catch (e) {
				_log("error", "rendering", e);
				await replace_fallback(this._$$_component);
			}
		} else if (this.#internal.render_step > 2) {
			// if not batching or cleaning up, queue a re-render
			this.#internal.queue_render = true;
		}
	}

	#run_cleanup() {
		this.#post_renders = [];

		let is_err = false;
		this.#cleanups.forEach((tear_down) => {
			try {
				tear_down();
			} catch (e) {
				_log("error", "cleanup", e);
				is_err = true;
			}
		});

		this.#cleanups = [];
		if (is_err) {
			throw new Error("Cleanup failed");
		}
	}

	#run_post_render() {
		this.#post_renders.forEach((tear_up) => {
			const res = tear_up.call(this);
			if (typeof res === "function") {
				tear_downs.unshift(res.bind(this));
			} else if (res != null) {
				_log("warn", "post-render", `"${res}" is not a function`);
			}
		});
	}

	async #render() {
		// batch state updates
		this.#internal.render_step = 1;
		await Promise.resolve();

		// run cleanups
		this.#internal.render_step = 2;
		this.#run_cleanup();

		// render
		this.#internal.render_step = 3;
		let exec_time = performance.now();
		let new_render = this.#fun();
		if (_$.is_promise(new_render)) {
			new_render = await new_render; // ONLY AWAIT POINT!
		}
		exec_time = performance.now() - exec_time;
		assert_connected(this._$$_component);
		this._$$_component.replaceChildren(...null_array(new_render));
		DEBUG_send(this._$$_component, "update", { exec_time });

		// run post renders
		this.#internal.render_step = 4;
		this.#run_post_render();

		// finish
		this.#internal.render_step = 0;
	}

	async #resolve_state() {
		// batching
		await Promise.resolve();

		// update
		let need_render = false;
		Object.entries(this.#tmp_obj).forEach(([key, value]) => {
			if (value !== this._$$_stale[key]) {
				// if it's the first time setting it, we don't render
				if (key in this._$$_stale) {
					need_render = true;
				}
				this._$$_stale[key] = value;
			}
		});
		// reset temp object and render if needed
		this.#tmp_obj = {};
		if (need_render) {
			this._$$_render();
		}
	}

	/**
	 * Given an identifier, such as a string or a symbol, find the closest parent whose state has such symbol.
	 * This can be used to communicate with other objects outside of jsPlus.
	 *
	 * @param {Symbol | string} key property key, such as symbol or string
	 * @returns {any} the property of the state if found otherwise undefined
	 */
	_$$_find_shared(key) {
		const node = find_shared_node(this._$$_component.parentNode, key);
		return SHARED.get(node)[key];
	}

	/**
	 * Resiter a function to post render actions
	 *
	 * @param {function()} fun
	 */
	set _$$_post_render(fun) {
		if (this.#internal.render_step === 4) {
			throw new Error("Cannot register post render during post render");
		}
		if (typeof fun !== "function") {
			throw new Error("post render needs to be a function");
		}
		this.#post_renders.push(fun);
	}

	/**
	 * Return the state of the component rendering.
	 * - 0 (falsy) not rendering
	 * - 1 (truthy) batching
	 * - 2 (truthy) clean up
	 * - 3 (truthy) rendering
	 * - 4 (truthy) post render
	 *
	 * @returns {number}
	 */
	get _$$_is_rendering() {
		return this.#internal.render_step;
	}
}

// SHARED STATES

const SHARED = new WeakMap();
/**
 * Find a node having a shared state with a certain key.
 *
 * @param {Node} node
 * @param {string | Symbol} key string or symbol to search as a owned property in the shared states
 * @returns {Node | undefined} node whose shared state has the key, otherwise undefined
 */
function find_shared_node(node, key) {
	while (node) {
		if (
			node instanceof jsPlusComponent &&
			Object.hasOwn(SHARED.get(node), key)
		) {
			return node;
		}
		node = node.parentNode;
	}
}

/**
 * Find a parent of component having a fallback and run and replace the component with it.
 *
 * If no such parent is found, remove the component itself.
 *
 * @param {Node} component
 */
async function replace_fallback(component) {
	const parent = find_shared_node(component, "_$$_on_fail");
	if (!parent) {
		_log(
			"warn",
			"error-fallback",
			"error boundary not found, unmounting component",
		);
		component.remove();
		return;
	}
	let fallback;
	try {
		fallback = SHARED.get(parent)._$$_on_fail();
		if (_$.is_promise(fallback)) {
			fallback = await fallback;
		}
	} catch (e) {
		_log("error", "error-fallback", parent, e);
		fallback = null;
	}
	assert_connected(parent);
	parent.replaceWith(...null_array(fallback));
}

////////////////////////////////////////////////// ROUTER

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

////////////////////////////////////////////////// MISC

_$.is_promise = function (obj) {
	return obj instanceof Promise;
};

function _log(type, source, ...messages) {
	console[type](`jsPlus ${source}:`, ...messages);
}

function noop() {}

function null_array(elem) {
	return elem != null ? [elem] : [];
}

function assert_connected(node) {
	if (!node.isConnected) {
		throw new Error("Component is not connected");
	}
}

const INFO = {
	VERSION: 7,
	START_TIME: new Date(),
	FUNCTIONS: ["_$", "_$$", "router"],
	PROPERTIES: ["_$$.state", "_$.templates", "_$.is_promise"],
};

// EXPORT

export { _$, _$$, INFO, router };

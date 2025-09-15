////////////////////////////////////////////////// DEBUGGING TOOLS

const METADATA = new WeakMap();
let _IS_DEBUG_OPEN = false;
let _DEBUG_COUNT = 0;
/**
 * Main function used to communicate to the extension
 *
 * @param {Node} node node the event originates from
 * @param {string} action action to pass, the supported ones are: add, delete, update
 * @param {number} exec_time execution time for the render
 */
function DEBUG_send(node, action, exec_time) {
	const metadata = METADATA.get(node);
	if (action === "update") {
		metadata.renders++;
		metadata.exec_time = exec_time;
	}

	if (_IS_DEBUG_OPEN) {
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
		log("log", "debug", "Handshake from extension received");
		// setup the document and send signal to the content.js
		_IS_DEBUG_OPEN = true;
		METADATA.set(document, { type: "setup" });
		DEBUG_send(document, "add");
		_IS_DEBUG_OPEN = false;
	} else if (action === "open" && !_IS_DEBUG_OPEN) {
		log("debug", "debug", "Opening debug");
		_IS_DEBUG_OPEN = true;
		// send a snapshot of the current DOM if the debugging is still closed
		const iter = document.createNodeIterator(
			document,
			NodeFilter.SHOW_COMMENT,
		);
		let node;
		while ((node = iter.nextNode())) { // skip document
			if (METADATA.has(node)) {
				DEBUG_send(node, "add");
			}
		}
		// keep the debug open!
	}
});

////////////////////////////////////////////////// CONNECT CALLBACK ELEMENT

class jsPlusConnect extends HTMLElement {
	#onconnect;

	/**
	 * @param {function(): void} onconnect function to run after connecting, "this" context will be passed to it
	 */
	constructor(onconnect) {
		super();
		this.style.setProperty("display", "none", "important");
		this.setAttribute("role", "none");

		this.#onconnect = function () {
			this.#onconnect = noop;
			onconnect.call(this);
		};
	}

	connectedCallback() {
		this.#onconnect();
	}
}
customElements.define("jsplus-connect", jsPlusConnect);

////////////////////////////////////////////////// TEMPLATING FUNCTION

/**
 * Custom templating engine. Plain text gets converted to a list of Nodes and falsy objects are skipped.
 * You can pass different object to the template:
 * - Node elements, they will be inserted as is,
 * - css objects via `_$css=${{display: "none"}}`,
 * - events via `_$on=${{click: my_function}}`,
 * - references via `const ref = {}; _$ref=${ref}`,
 * - promises, which will be attached and templated after the element is attached to the DOM `<p>${fetch("some_text").then(r => r.json())}</p>`.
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

/**
 * @param {Promise<any>} promise
 * @returns {Promise<undefined>}
 */
function fun_promise(promise) {
	return async function () {
		try {
			const res = await promise;
			this.replaceWith(res instanceof Node ? res : _$`${res}`);
		} catch (e) {
			log("error", "promise", e);
			this.remove();
		}
	};
}

class _$_proc_node {
	queue = [];
	is(value) {
		return value instanceof Node || is_promise(value);
	}
	read(value) {
		const new_node = is_promise(value)
			? new jsPlusConnect(fun_promise(value))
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

/**
 * This function is a decorator that allows creating stateful components in vanilla js.
 * Use "this" to access the state and its methods:
 * - `_$$_render`: render the new state;
 * - `_$$_find_shared`: find a shared property in a parent element, for example a symbol;
 * - `_$$_post_render`: run with a callback that will be executed after the rendering phase;
 * - `_$$_render_step`: return the current rendering phase;
 * - `_$$_stale`: stale object, can attach any property and access at any time;
 * - `_$$_react`: reactive wrapper around `_$$_stale`, modify and if after batching modification the stale state has changed, trigger a re-render;
 * -` _$$_shared`: state visible from other components (via `_$$_find_shared`);
 * - `_$$_shared._$$_on_fail`: error boundary, attach it a function to run when a subcomponent fails, and if it returns an element, use that in place of the current component;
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
 * 		<p _$on=${{click: () => ref.count++}}>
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
	if (typeof fun !== "function") {
		throw new Error("_$$ needs to decorate a function");
	}

	return function (...args) {
		const delim_start = document.createComment("");
		const delim_end = document.createComment("");

		const state = new State(fun, args, delim_start, delim_end);

		const frag = document.createDocumentFragment();
		frag.append(
			delim_start,
			new jsPlusConnect(function () {
				DEBUG_send(delim_start, "add");
				DEBUG_send(delim_end, "add");
				state._$$_render();
			}),
			delim_end,
		);
		return frag;
	};
}

const COMP = new WeakMap();

/**
 * cleanup a node with jsPlus component in it.
 *
 * It will trigger the necessary cleanups and then remove the component.
 *
 * @param {Node} node any document node
 */
function _$$_remove(node) {
	const iter = document.createNodeIterator(
		node,
		NodeFilter.SHOW_COMMENT,
	);
	let cur_node = node;
	while (cur_node) {
		if (COMP.has(cur_node)) {
			COMP.get(cur_node).cleanup();
		}
		if (METADATA.has(cur_node)) {
			DEBUG_send(cur_node, "remove");
		}
		cur_node = iter.nextNode();
	}
	node.remove();
}

function getBetweenComment(delim_start, include = false) {
	const { end } = COMP.get(delim_start);

	const nodes = include ? [delim_start] : [];
	let node = delim_start;
	while ((node = node.nextSibling) !== end) {
		if (!node) {
			throw new Error("End delimiter not found");
		}
		nodes.push(node);
	}
	if (include) nodes.push(end);
	return nodes;
}

function async_jump(n = 1) {
	let res = Promise.resolve();
	for (let i = 1; i < n; i++) {
		res = res.then();
	}
	return res;
}

const DERIVED = new WeakMap();
class Signal {
	#fun;
	#equal;
	#signals;
	#val;

	/**
	 * @param {{fun: function(...any): any, init: any, equal: function(a, b): boolean}}
	 * @param {...Signal} signals
	 */
	constructor({ fun, init, equal = (a, b) => Object.is(a, b) }, ...signals) {
		if (typeof fun !== "function") {
			throw new Error("Can only pass a function");
		}
		if (signals.some((s) => !(s instanceof Signal))) {
			throw new Error("Signals can only depend on other signals");
		}
		if (is_promise(init)) {
			throw new Error("Initial value cannot be a promise");
		}
		this.#fun = fun;
		this.#val = init;
		this.#equal = equal;
		this.#signals = signals;

		signals.forEach((s) => DERIVED.get(s).push(this));
		DERIVED.set(this, []);

		// evaluate!
		this.set();
	}

	get get() {
		return this.#val;
	}

	get len() {
		return this.#signals.length;
	}

	async set(fun) {
		let new_val;
		if (this.len) {
			// dependent signals
			if (fun) {
				throw new Error("Dependent signals can only be re-evaluated");
			}
			// batching only when we depend on multiple signals
			if (this.len > 1) {
				await async_jump(this.len);
			}
			new_val = this.#fun.call(this, ...this.#signals.map((s) => s.get));
		} else {
			// root signals
			new_val = (fun ?? this.#fun).call(this, this.#val);
		}

		if (is_promise(new_val)) {
			new_val = await new_val;
		}

		// propagate if changes
		if (!this.#equal(this.#val, new_val)) {
			this.#val = new_val;
			DERIVED.get(this).map((d) => d.set());
		}
	}
}

Object.freeze(Signal.prototype);
Object.freeze(Signal);

class State {
	// states
	#stale;
	#react;
	#shared = {};

	// render
	#args;
	#fun;
	#delim_start;

	// render internals
	#cleanups = [];
	#post_renders = [];
	#render_step = "free";
	#render_flow = Promise.resolve();

	/**
	 * @param {function(...any)} fun
	 * @param {Node} delim_start
	 * @param {Node} delim_end
	 */
	constructor(fun, args, delim_start, delim_end) {
		METADATA.set(delim_start, {
			type: "delim_start",
			name: fun.name,
			id: _DEBUG_COUNT++,
			renders: 0,
			exec_time: 0,
		});
		METADATA.set(delim_end, { type: "delim_end", id: _DEBUG_COUNT++ });

		// since we do not bind, we can actually change args at runtime!
		this.#args = args.map((s) => s instanceof Signal ? s.get : s);
		this.#fun = () => fun.call(this, ...this.#args);
		this.#delim_start = delim_start;

		// create signal for capturing changes in arguments
		const idx = [];
		args.forEach((s, i) => (s instanceof Signal) && idx.push(i));
		if (idx.length) {
			new Signal({
				fun: (...s_vals) => {
					this.#add_flow(() =>
						s_vals.forEach((v, i) => this.#args[idx[i]] = v)
					);
					this._$$_render();
				},
				equal: array_equal,
			}, ...idx.map((i) => args[i]));
		}

		// STATES
		const { stale, react } = this.#get_states();
		this.#stale = stale;
		this.#react = react;

		COMP.set(delim_start, {
			shared: this.#shared,
			cleanup: () => this.#run_cleanup(),
			end: delim_end,
		});

		Object.freeze(this); // private methods are untouched
	}

	/////////////////////////////////// RENDERING CYCLE

	/**
	 * Add functions to the workflow
	 *
	 * @param {...function()} funs
	 */
	#add_flow(...funs) {
		if (this.#render_step === "failed") {
			throw new Error("Interacting with state after a failure");
		}
		funs.forEach((fun) => {
			this.#render_flow = this.#render_flow.then(fun);
		});
		this.#render_flow = this.#render_flow.catch((e) => this.#fallback(e));
	}

	#run_cleanup() {
		this.#render_step = "cleanup";

		const cleanup = this.#cleanups.reverse().map(promise_wrap);
		this.#post_renders = [];
		this.#cleanups = [];

		return Promise.all(cleanup);
	}

	async #render() {
		// RENDER PHASE
		this.#render_step = "render";

		let exec_time = performance.now();
		let new_render = this.#fun();
		if (is_promise(new_render)) {
			new_render = await new_render;
		}
		exec_time = performance.now() - exec_time;

		// REPLACE OLD WITH NEW RENDER
		getBetweenComment(this.#delim_start).forEach(_$$_remove);
		if (new_render != null) {
			this.#delim_start.after(new_render);
		}
		DEBUG_send(this.#delim_start, "update", exec_time);

		// POST RENDER PHASE
		this.#render_step = "post render";

		// if they are sync they run synchronously, one after the other, then they are awaited - no fail here
		const pr = await Promise.allSettled(
			this.#post_renders.map(promise_wrap),
		);
		let err;
		pr.forEach(({ status, reason, value }) => {
			if (status === "rejected") {
				err = reason;
			} else if (typeof value === "function") {
				this.#cleanups.push(value.bind(this));
			} else if (value != null) {
				log("warn", "post-render", `"${value}" is not a function`);
			}
		});
		return err ? Promise.reject(err) : Promise.resolve();
	}

	/**
	 * Find a parent of component having a fallback and run and replace the component with it.
	 *
	 * If no such parent is found, remove the component itself.
	 *
	 * Returns a rejected promise so to block the flow.
	 *
	 * @param {Error} err
	 * @returns {Promise}
	 */
	async #fallback(err) {
		log("error", this.#render_step, err);
		this.#render_step = "failed";

		let boundary = find_shared_node(this.#delim_start, "_$$_on_fail");
		let fallback;
		if (boundary) {
			try {
				const on_fail = COMP.get(boundary).shared._$$_on_fail;
				fallback = on_fail.call(this, err);
				if (is_promise(fallback)) {
					fallback = await fallback;
				}
			} catch (e) {
				log("error", "error-fallback", e);
				fallback = null;
			}
		} else {
			log("warn", "error-fallback", "error boundary not found");
			boundary = this.#delim_start;
		}
		// replacing with fallback if it exists
		log("debug", "error-fallback", "unmounting component");
		if (fallback != null) {
			boundary.before(fallback);
		}
		getBetweenComment(boundary, true).forEach(_$$_remove);

		return new Promise(noop); // pending promise, stop the chain
	}

	/**
	 * Schedule render of the component. The function is asynchronous to await on async components and do state batching.
	 * The batching is done via microqueue. If the render fails, a fallback component is used instead.
	 */
	_$$_render() {
		this.#add_flow(
			() => this.#run_cleanup(),
			() => this.#render(),
			() => this.#render_step = "free",
		);
	}

	/**
	 * Register a function to post render actions
	 *
	 * @param {function(): any} fun
	 */
	_$$_post_render(fun) {
		if (this.#render_step !== "render") {
			throw new Error("Can register post render only during rendering");
		}
		if (typeof fun !== "function") {
			throw new Error("Post render needs to be a function");
		}
		this.#post_renders.push(fun.bind(this));
	}

	get _$$_render_step() {
		return this.#render_step;
	}

	/////////////////////////////////// STATES

	/**
	 * Reactive states are proxies over stale that schedule re-renders when the state is going to change.
	 *
	 * @returns {{stale: Object, react: ProxyConstructor}} the proxy reactive state
	 */
	#get_states() {
		const stale = {};
		let tmp_obj = {};
		let scheduled = false;

		const resolve_and_render = () => {
			this.#render_step = "state resolution";

			// resolve
			let changed = false;
			for (const key in tmp_obj) {
				const value = tmp_obj[key];
				if (key in stale && !Object.is(value, stale[key])) {
					changed = true;
				}
				stale[key] = value;
			}

			// clear and re-render
			tmp_obj = {};
			scheduled = false;
			if (changed) {
				this._$$_render();
			}
		};

		return {
			stale,
			react: new Proxy(stale, {
				set: (_stale, key, value) => {
					tmp_obj[key] = value;
					if (!scheduled) {
						scheduled = true;
						this.#add_flow(resolve_and_render);
					}
					return true;
				},
				get: (stale, key) => {
					return key in tmp_obj ? tmp_obj[key] : stale[key];
				},
				deleteProperty: (_stale, key) => {
					delete tmp_obj[key];
					return true;
				},
			}),
		};
	}

	/**
	 * Given an identifier, such as a string or a symbol, find the closest parent whose state has such symbol.
	 * This can be used to communicate with other objects outside of jsPlus.
	 *
	 * @param {Symbol | string} key property key, such as symbol or string
	 * @returns {any} the property of the state if found otherwise undefined
	 */

	_$$_find_shared(key) {
		const node = find_shared_node(this.#delim_start.parentNode, key);
		return COMP.get(node).shared[key];
	}

	get _$$_shared() {
		return this.#shared;
	}

	get _$$_stale() {
		return this.#stale;
	}

	get _$$_react() {
		return this.#react;
	}
}

// set prototype to _$$ and freeze => immutable methods and this is instance of _$$
Object.setPrototypeOf(State.prototype, _$$.prototype);
Object.freeze(State.prototype);
Object.freeze(State);

// SHARED STATES

/**
 * Find a node having a shared state with a certain key.
 *
 * @param {Node} node
 * @param {string | Symbol} key string or symbol to search as a owned property in the shared states
 * @returns {Node | undefined} node whose shared state has the key, otherwise undefined
 */
function find_shared_node(node, key) {
	for (const parent of iter_parents(node)) {
		if (COMP.has(parent) && key in COMP.get(parent).shared) {
			return parent;
		}
	}
}

/**
 * To find a parent, following this algorithm: iterate through previous siblings.
 *
 * @param {Node} node can be any node
 * @returns {Iterable<Node>}
 */
function* iter_parents(node) {
	const comments = new Set();
	while (node) {
		if (METADATA.has(node)) { // both delim_start and delim_end have metadata
			comments.add(node);
			// If delim_start and have not met its delim_end, then it's a parent because it's in between
			const end = COMP.get(node)?.end;
			if (end && !comments.has(end)) {
				yield node;
			}
		}
		// previous sibling, and if not found then parent
		node = node.previousSibling ?? node.parentNode;
	}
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
	log("debug", "router", "Using jsPlus router");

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

function promise_wrap(fun, ...args) {
	try {
		return Promise.resolve(fun.call(this, ...args));
	} catch (e) {
		return Promise.reject(e);
	}
}

function array_equal(a, b) {
	if (!Array.isArray(a) || !Array.isArray(b) || (a.length !== b.length)) {
		return false;
	}
	for (let i = 0; i < a.length; i++) {
		if (!Object.is(a[i], b[i])) return false;
	}
	return true;
}

function is_promise(obj) {
	return typeof obj?.then === "function";
}

function log(type, source, ...messages) {
	console[type](`jsPlus ${source}:`, ...messages);
}

function noop() {}

const INFO = {
	VERSION: 9,
	START_TIME: new Date(),
	FUNCTIONS: ["_$", "_$$", "_$$_remove", "router"],
	PROPERTIES: ["_$.templates"],
};

// EXPORT

export { _$, _$$, _$$_remove, INFO, router, Signal };

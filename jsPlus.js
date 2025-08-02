// INFO:
// it is in general safe to add, remove and move nodes that are not comments.
// always load the script using defer or import after parsing the necessary nodes

// COMMENT NODES

const METADATA = Symbol("Metadata");
const RENDER = Symbol("Render");

function new_comment_delims(identifier) {
	const delim = document.createComment("");
	const delim_end = document.createComment("");
	delim[METADATA] = { node_type: "delim", identifier: identifier || "*" };
	delim[RENDER] = {};
	delim_end[METADATA] = { node_type: "delim_end" };
	delim_end[RENDER] = {};

	return [delim, delim_end];
}

function new_comment_promise(value) {
	const promise = document.createComment("");
	promise[METADATA] = { node_type: "promise" };
	promise[RENDER] = {
		_$$_tear_up: function () {
			value
				.then((res) =>
					promise.replaceWith(res instanceof Node ? res : _$`${res}`)
				)
				.catch((err) => {
					console.error(err);
					DEBUG_send_contentjs(promise, "update", {
						name: err.name,
						message: err.message,
					});
				});
		},
	};

	return promise;
}

// DEBUGGING TOOLS

let _IS_DEBUG_OPEN = false;
let _DEBUG_COUNT = 0;
function DEBUG_send_contentjs(node, action, err) {
	if (ENV === "development" && _IS_DEBUG_OPEN) {
		DEBUG_send_node_info(node, action, err);
	}
}

/**
 * Main function used to communicate to the extension
 *
 * @param {Node} node node the event originates from
 * @param {string} action action to pass, the supported ones are: add, delete, update
 * @param {Object} err error to display
 */
function DEBUG_send_node_info(node, action, err) {
	node[METADATA].id ??= _DEBUG_COUNT++; // add unique id the first time

	const new_node_msg = new CustomEvent("_$_dom_info", {
		detail: { action, ...node[METADATA], err },
		bubbles: true,
		composed: true,
	});
	if (action === "remove") { // the node is removed so we use _DEBUG_COUNT
		document.dispatchEvent(new_node_msg);
	} else {
		node.dispatchEvent(new_node_msg);
	}
}

// in case it takes long time to spin up the framework, keep in memory that the handshake was requested
let _$_handshake_query = false;
document.addEventListener("_$_handshake", () => {
	_$_handshake_query = true;
	if (_$.root) {
		reply_handshake();
	}
});

function reply_handshake() {
	if (_$_handshake_query) {
		console.debug("Handshake received in the client");
		DEBUG_send_node_info(_$.root, "add");

		// only in development mode we send signals
		if (ENV === "development") {
			_IS_DEBUG_OPEN = true;
			walk_comments(
				_$.root,
				(comment) => DEBUG_send_node_info(comment, "add"),
			);
		}
		_$_handshake_query = false;
	}
}

// SCHEDULER

/**
 * The scheduler looks for attached or removed notes. It schedules the rendering of comment promises runs callbacks when
 * delimiters of components get attached and removed from the DOM.
 */
const COMMENTS_OBSERVER = new MutationObserver((records) => {
	for (const record of records) {
		// run cleanups and then set up new promises and components
		record.removedNodes.forEach((n) => {
			walk_comments(n, (comment) => {
				if (comment[RENDER]._$$_tear_down) {
					comment[RENDER]._$$_tear_down();
					delete comment[RENDER]._$$_tear_down;
				}
				DEBUG_send_contentjs(comment, "remove");
			});
		});
		record.addedNodes.forEach((n) => {
			walk_comments(n, (comment) => {
				if (comment[RENDER]._$$_tear_up) {
					comment[RENDER]._$$_tear_up();
					delete comment[RENDER]._$$_tear_up;
				}
				DEBUG_send_contentjs(comment, "add");
			});
		});
	}
});

/**
 * Walk the tree starting from root and run a callback on each node of the subtree.
 *
 * @param {Node} root initial node
 * @param {function} fun callback
 */
function walk_comments(root, fun) {
	const node_iterator = document.createNodeIterator(
		root,
		NodeFilter.SHOW_COMMENT,
	);
	let comment;
	while ((comment = node_iterator.nextNode())) {
		if (comment[RENDER]) {
			fun(comment);
		}
	}
}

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
	prop_root.innerHTML = string_template;

	// write the templates
	templates.forEach((templ) => templ.write(prop_root.content));

	return prop_root.content;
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
			? new_comment_promise(value)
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
 * This function is a decorator that allows creating states in your vanilla js function.
 * Use "this" to access states directly and call the special property this._$$_render to trigger a rerender.
 * You can attach a callback to this._$$_post_render to run after the component has been attached to the DOM.
 * You can also attach this._$$_on_fail to run a fallback function when the component fails rendereing.
 * In this case, the return value of this._$$_on_fail will be used instead.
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
		const [delim, delim_end] = new_comment_delims(fun.name);

		async function exec_fun() {
			let res, res_err;
			try {
				const time = Date.now();
				res = fun.call(state, ...args);
				if (_$.is_promise(res)) {
					res = await res;
				}
				delim[METADATA].exec_time = Date.now() - time;
			} catch (err) {
				console.error(err);
				res_err = { name: err.name, message: err.message };
				if (state._$$_on_fail) {
					res = state._$$_on_fail();
					delete state._$$_on_fail;
				} else {
					res = null;
				}
			}
			return [res, res_err];
		}

		async function schedule_render() {
			if (!delim[RENDER]._$$_is_rendering) {
				delim[RENDER]._$$_is_rendering = true;
				// yield control back to the event loop and batch state updates
				await Promise.resolve();

				remove_between(delim, delim_end);
				const [new_render, err] = await exec_fun();
				if (new_render != null) { // add the new element if not nullish
					delim.after(new_render);
				}
				delim[RENDER]._$$_is_rendering = false;
				DEBUG_send_contentjs(delim, "update", err);

				requestAnimationFrame(() => run_post_effects(delim, state));
			}
		}

		seal_property(state, "_$$_render", schedule_render);

		// first time setup when connecting to the DOM
		delim[RENDER]._$$_is_rendering = false;
		delim[RENDER]._$$_tear_up = schedule_render;

		const res = document.createDocumentFragment();
		res.append(delim, delim_end);
		return res;
	}
	return wrapper;
}

function remove_between(delim, delim_end) {
	const prev_nodes = [];
	let next_sibling = delim.nextSibling;
	while (next_sibling !== delim_end) {
		if (!next_sibling) {
			throw new Error("Rendering component detatched from DOM");
		}
		prev_nodes.push(next_sibling);
		next_sibling = next_sibling.nextSibling;
	}
	// remove them if no error and attach the new elements
	prev_nodes.forEach((n) => n.remove());
}

seal_property(_$$, "state", function (obj = {}) {
	obj._$$_render = function () {
		throw new Error("State not yet initialised");
	};
	return Object.setPrototypeOf(obj, _$$.prototype);
});

/**
 * Run tear down and then tear up when rerendering a component
 *
 * @param {Comment} delim
 * @param {_$$} state
 */
function run_post_effects(delim, state) {
	if (delim[RENDER]._$$_tear_down) {
		delim[RENDER]._$$_tear_down();
		delete delim[RENDER]._$$_tear_down;
	}
	if (state._$$_post_render) {
		const res = state._$$_post_render();
		if (typeof res === "function") {
			delim[RENDER]._$$_tear_down = res;
		}
		delete state._$$_post_render;
	}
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
 * @param {Node} props.root Node to attach initially
 * @param {function(W)} props.serve_page function that opens the pages
 * @param {function(Object | string): W} props.get_page pass popstate event or "restore" and get the current page - read the url pathname if left undefined
 * @param {function(W): [Object, string | URL | null]} props.put_page put a new page in the browser - argument of serve_page if left undefined
 * @returns {function(W, string)}
 */
function router(
	{
		root = document,
		serve_page,
		get_page = () => globalThis.location.pathname,
		put_page = (page) => [{}, page],
	},
) {
	console.debug("Using jsPlus router");

	// start the framework
	seal_property(_$, "root", root);
	root[METADATA] = { node_type: "root", env: ENV };
	COMMENTS_OBSERVER.observe(root, {
		childList: true,
		subtree: true,
	});
	reply_handshake();

	if (!serve_page) {
		return () => {};
	}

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
		}, 0);
	};
}

// MISC

_$.is_promise = function (obj) {
	return obj instanceof Promise;
};

const ENV = (() => {
	try {
		return process.env.NODE_ENV;
	} catch (_) {
		return globalThis._$$_MODE ?? "development";
	}
})();

// EXPORT

export { _$, _$$, router };

seal_property(
	_$,
	"INFO",
	Object.freeze({
		VERSION: 4,
		START_TIME: new Date().toISOString(),
		FUNCTIONS: ["_$", "_$$", "router"],
		IMMUTABLE_PROPERTIES: [
			"_$$.state",
			"_$.INFO",
			"_$.templates",
			"_$.root",
		],
		MUTABLE_PROPERTIES: ["_$.is_promise"],
	}),
);

// COMMENT NODES

const COMMENT = Symbol("COMMENT");

function new_comment_delims(fun) {
	const delim = document.createComment("");
	const delim_end = document.createComment("");
	delim[COMMENT] = "delim";
	delim_end[COMMENT] = "delim";

	DEBUG_set_delims(delim, delim_end, fun);
	return [delim, delim_end];
}

function new_comment_promise(value) {
	const comment = document.createComment("");
	comment[COMMENT] = "promise";
	comment._$$_tear_up = function () {
		value.then((res) =>
			this.replaceWith(res instanceof Node ? res : _$`${res}`)
		);
	};

	DEBUG_set_promise(comment);
	return comment;
}

// !debug!

let NUM_COMMENT = BigInt(0);

function DEBUG_update_delims(delim, delim_end) {
	if (!globalThis._$$_PROD) {
		let [num_id, fun_name, , start_time, , num_render] = delim.nodeValue
			.split(" | ");

		num_render++;
		const last_time = new Date().toISOString();
		delim.nodeValue =
			`${num_id} | ${fun_name} | start | ${start_time} | ${last_time} | ${num_render}`;
		delim_end.nodeValue = `${num_id} | ${fun_name} | end`;
	}
}

function DEBUG_set_delims(delim, delim_end, fun) {
	if (!globalThis._$$_PROD) {
		const fun_name = fun.name || "*";
		const start_time = new Date().toISOString();
		delim.nodeValue =
			`${NUM_COMMENT} | ${fun_name} | start | ${start_time} | ${start_time} | -1`;
		delim_end.nodeValue = `${NUM_COMMENT} | ${fun_name} | end `;

		NUM_COMMENT++;
	}
}

function DEBUG_set_promise(comment) {
	if (!globalThis._$$_PROD) {
		const start_time = new Date().toISOString();
		comment.nodeValue = `${NUM_COMMENT} | promise | ${start_time}`;

		NUM_COMMENT++;
	}
}

// SCHEDULER

/**
 * The scheduler looks for attached or removed notes. It schedules the rendering of comment promises runs callbacks when
 * delimiters of components get attached and removed from the DOM.
 */
const CLEANUP_OBSERVER = new MutationObserver((records) => {
	for (const record of records) {
		// run cleanups and then set up new promises and components
		for (const removedNode of record.removedNodes) {
			walk_comments(removedNode, (comment) => {
				if (comment[COMMENT] && comment._$$_tear_down) {
					comment._$$_tear_down();
					delete comment._$$_tear_down;
				}
			});
		}
		for (const addedNode of record.addedNodes) {
			walk_comments(addedNode, (comment) => {
				if (comment[COMMENT] && comment._$$_tear_up) {
					comment._$$_tear_up();
					delete comment._$$_tear_up;
				}
			});
		}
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
		fun(comment);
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
	prop_root.innerHTML = string_template.trim();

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
 * You cann attach a callback to this._$$_post_render to run after the component has been attached to the DOM.
 *
 * @example
 * 	const Counter = _$$(function () {
 * 		this.count = this.count ?? 0;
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
 * 		this.count = this.count ?? 1;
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
 * @param {function(...any)} fun any function that returns a _$ type (list of nodes).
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
		const [delim, delim_end] = new_comment_delims(fun);
		DEBUG_update_delims(delim, delim_end);

		function after_eval(new_render) {
			if (!(new_render instanceof Node)) {
				throw new Error("Components need to return a list of Nodes");
			}
			replace_between(delim, delim_end, new_render);
			DEBUG_update_delims(delim, delim_end);
			delim._$$_is_rendering = false;
			requestAnimationFrame(() => run_post_effects(delim, state));
		}

		function schedule_render() {
			if (!delim._$$_is_rendering) {
				delim._$$_is_rendering = true;
				queueMicrotask(() => {
					const new_render = fun.call(state, ...args);
					return _$.is_promise(new_render)
						? new_render.then(after_eval)
						: after_eval(new_render);
				});
			}
		}

		seal_property(state, "_$$_render", schedule_render);

		// first time setup when connecting to the DOM
		delim._$$_is_rendering = false;
		delim._$$_tear_up = schedule_render;

		const res = document.createDocumentFragment();
		res.append(delim, delim_end);
		return res;
	}
	return wrapper;
}

function replace_between(delim, delim_end, new_render) {
	const curr_render = [];
	let next_sibling = delim.nextSibling;
	while (next_sibling !== delim_end) {
		if (!next_sibling) {
			throw new Error("Rendering component detatched from DOM");
		}
		curr_render.push(next_sibling);
		next_sibling = next_sibling.nextSibling;
	}
	// remove them if no error and attach the new elements
	curr_render.forEach((n) => n.remove());
	delim.after(new_render);
}

seal_property(_$$, "state", function (obj = {}) {
	obj._$$_render = function () {
		throw new Error("State not yet initialised");
	};
	return Object.setPrototypeOf(obj, _$$.prototype);
});

function run_post_effects(delim, state) {
	if (delim._$$_tear_down) {
		delim._$$_tear_down();
		delete delim._$$_tear_down;
	}
	if (state._$$_post_render) {
		const res = state._$$_post_render();
		if (typeof res === "function") {
			delim._$$_tear_down = res;
		}
		// post render action are set arbitrarily at each render
		delete state._$$_post_render;
	}
}

// UTILITIES

// router

/**
 * Use the router as a decorator to your page opener. It will manage the browser history automatically.
 * Moreover, you can pass a new parameter to your page opener called call_type and override the history by setting it to "replace"
 * When call_type === "restore" (restore the page, say after a reload), the router would run get_page() (or read from the url).
 * In this case, page will be used if get_page is falsy.
 *
 * @template W
 * @param {function(): array<Node>} onload function to trigger on load, returns mount point and first Node.
 * This function is awaited, so can provide a synchronous loading point.
 * The app will observe the parent of the mount point and substitute the mount point with the provided Node.
 * @param {function(W)} serve_page function that opens the pages
 * @param {function(object | string): W} get_page pass popstate event or "restore" and get the current page - read the url pathname if left undefined
 * @param {function(W): [object, string, string | URL | null]} put_page put a new page in the browser - argument of serve_page if left undefined
 * @returns {function(W, string)}
 */
function router(
	onload,
	serve_page,
	get_page = () => globalThis.location.pathname,
	put_page = (page) => [{}, page],
) {
	console.debug("Using jsPlus router");

	document.addEventListener("DOMContentLoaded", function () {
		const nodes = onload();
		if (_$.is_promise(nodes)) {
			nodes.then((res) => initial_setup(...res));
		} else {
			initial_setup(...nodes);
		}
	});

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

/**
 * Substitute the mount point with the initial render, and set the parent to be the observer.
 *
 * The parent will be set as a property of _$.
 *
 * @param {Node} mount_point
 * @param {Node} first_render
 */
function initial_setup(mount_point, first_render) {
	seal_property(_$, "root", mount_point.parentNode);
	CLEANUP_OBSERVER.observe(mount_point.parentNode, {
		childList: true,
		subtree: true,
	});
	mount_point.replaceWith(first_render);
}

// MISC

_$.is_promise = function (obj) {
	return obj instanceof Promise;
};

// EXPORT

globalThis._$$_VERSION = 3;

export { _$, _$$, router };

seal_property(
	_$,
	"INFO",
	Object.freeze({
		FUNCTIONS: ["_$", "_$$", "router"],
		IMMUTABLE_PROPERTIES: [
			"_$$.state",
			"_$.INFO",
			"_$.templates",
			"_$.root",
		],
		MUTABLE_PROPERTIES: ["_$.is_promise"],
		GLOBALS: ["_$$_VERSION, _$$_PROD"],
	}),
);

// MODULE UTILS

function seal_property(obj, name, val) {
	Object.defineProperty(obj, name, {
		value: val,
		enumerable: false,
		configurable: false,
		writable: false,
	});
}

// TEMPLATE CLASS

/**
 * These elements will run the provided callback after getting attached to the DOM.
 */
class HTMLPromise extends HTMLElement {
	#after_render;

	constructor(after_render) {
		super();
		this.#after_render = after_render;
		this.style.setProperty("display", "none", "important");
		Object.freeze(this);
	}

	connectedCallback() {
		this.#after_render();
	}
}
customElements.define("html-promise", HTMLPromise);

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
		if (_$.is_promise(value)) {
			value = new HTMLPromise(_$_proc_node.get_promise_after(value));
		}
		this.queue.push(value);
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

	static get_promise_after(value) {
		return async function () {
			let res = await value;
			if (!(res instanceof Node)) {
				res = _$`${res}`;
			}
			this.replaceWith(res); // bind to the original promise element
		};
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
		const delim = new_delimiter(state);
		const delim_end = new_delimiter(state);
		update_debug_comments(delim, delim_end, fun);
		delim.is_rendering = false;

		function after_eval(new_render) {
			if (!(new_render instanceof Node)) {
				throw new Error("Components need to return a list of Nodes");
			}
			replace_between(delim, delim_end, new_render);
			update_debug_comments(delim, delim_end, fun);
			delim.is_rendering = false;
			requestAnimationFrame(() => run_post_effects(delim, state));
		}

		function schedule_render() {
			if (!delim.is_rendering) {
				delim.is_rendering = true;
				requestAnimationFrame(() => {
					const new_render = fun.call(state, ...args);
					return _$.is_promise(new_render)
						? new_render.then(after_eval)
						: after_eval(new_render);
				});
			}
		}

		seal_property(state, "_$$_render", schedule_render);

		// set the rendering to be picked up by the mutation observer
		delim._$$_first_render = schedule_render;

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

/**
 * Clean up registry for comments nodes when there is no cleanup action.
 */
const COMMENT_OPTIMIZE_CLEANUP = new FinalizationRegistry((comment) => {
	if (!comment._$$_cleanup) {
		comment.remove();
	}
});
const DELIMIT_SYM = Symbol("delimiter");
function new_delimiter(state) {
	const comment = document.createComment("");
	comment[DELIMIT_SYM] = true;
	COMMENT_OPTIMIZE_CLEANUP.register(state, comment);
	return comment;
}

function run_post_effects(delim, state) {
	if (delim._$$_cleanup) {
		delim._$$_cleanup();
		delete delim._$$_cleanup;
	}
	if (state._$$_post_render) {
		const res = state._$$_post_render();
		if (typeof res === "function") {
			delim._$$_cleanup = res;
		}
		delete state._$$_post_render;
	}
}

/**
 * Every time a node is removed, we scroll throw the DOM and check for removed comments to trigger cleanups.
 */
const CLEANUP_OBSERVER = new MutationObserver((records) => {
	for (const record of records) {
		// render first time inserted comments
		for (const addedNode of record.addedNodes) {
			walk_comments(addedNode, (delim) => {
				if (delim[DELIMIT_SYM] && delim._$$_first_render) {
					delim._$$_first_render(); // this is already non synchronous under the hood
					delete delim._$$_first_render;
				}
			});
		}
		// run cleanups when delimiters get removed
		for (const removedNode of record.removedNodes) {
			walk_comments(removedNode, (delim) => {
				if (delim[DELIMIT_SYM] && delim._$$_cleanup) {
					queueMicrotask(delim._$$_cleanup); // prevent starving the main thread
					delete delim._$$_cleanup;
				}
			});
		}
	}
});

function walk_comments(root, fun) {
	const treeWalker = document.createTreeWalker(root, NodeFilter.SHOW_COMMENT);
	let delim = root;
	while (delim) {
		fun(delim);
		delim = treeWalker.nextNode();
	}
}
function start_observer() {
	CLEANUP_OBSERVER.observe(document.body, {
		childList: true,
		subtree: true,
	});
}

// !debug!
let NUM_COMMENT = BigInt(0);
function update_debug_comments(delim, delim_end, fun) {
	if (globalThis._$_MODE === "dev") {
		let unique_num = NUM_COMMENT;
		const fun_name = fun.name || "*";
		const last_time = new Date().toISOString();
		let start_time = last_time;
		let num_render = 0;
		if (delim.nodeValue) {
			[unique_num, , , start_time, , num_render] = delim.nodeValue.split(
				" | ",
			);
			num_render++;
		} else {
			NUM_COMMENT++; // increase the new unique counter by one
		}

		delim.nodeValue =
			`${unique_num} | ${fun_name} | start | ${start_time} | ${last_time} | ${num_render}`;
		delim_end.nodeValue = `${unique_num} | ${fun_name} | end `;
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
 * The router creates a task on the macro queue, effectively allowing the current callstack to end first.
 *
 * @template W
 * @param {function()} onload function to trigger on load
 * @param {function(W)} serve_page function that opens the pages
 * @param {function(object): W} get_page pass popstate event or "restore" and get the current page - read the url pathname if left undefined
 * @param {function(W): [object, string, string | URL | null]} put_page put a new page in the browser - argument of serve_page if left undefined
 * @returns {function(W, string)}
 */
function router(
	onload,
	serve_page,
	get_page = () => globalThis.location.pathname,
	put_page = (page) => [{}, page],
) {
	console.debug("Using _$ router");

	document.addEventListener("DOMContentLoaded", () => {
		start_observer();
		onload?.();
	});

	if (!serve_page) {
		return;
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

// EXPORT

globalThis._$_MODE = "dev";

export { _$, _$$, router };

seal_property(
	_$,
	"INFO",
	Object.freeze({
		VERSION: 2,
		FUNCTIONS: ["_$", "_$$", "router"],
		"IMMUTABLE PROPERTIES": ["_$$.state", "_$.INFO", "_$.templates"],
		"MUTABLE PROPERTIES": ["_$.is_promise"],
	}),
);

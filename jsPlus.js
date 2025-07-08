// CLASS UTILS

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
 * These elements will run the provided callback after getting attached to the DOM and then remove itself.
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
 * Custom templating engine. Plain text gets converted to an html element.
 * If the objects passed to _$ are html element, they are kept as is, otherwise they get converted to strings.
 * Falsy objects are skipped.
 * You can also pass promises, these will be iteratively rendered using this template once the element is attached to the DOM.
 *
 * @param {Array<string>} strings
 * @param  {...any} values
 * @returns {Array<Node>}
 */
function _$(strings, ...values) {
	// initialise templating classes
	const templates = TEMPLATES.map((t) => new t());

	// strings are added as-is
	const string_elements = [];
	for (let i = 0; i < values.length; i++) {
		string_elements.push(strings[i]);
		// flatten the array if nested and filter out falsy values
		[values[i]]
			.flat(Infinity)
			.filter((e) => e)
			.forEach((value) => {
				const prev_t = string_elements.at(-1);
				for (const templ of templates) {
					if (templ.is(value, prev_t)) {
						value = templ.read(value, prev_t);
						break;
					}
				}
				string_elements.push(value.toString());
			});
	}
	string_elements.push(strings[strings.length - 1]);

	const prop_root = document.createElement("div");
	prop_root.innerHTML = string_elements.join("");

	// write the templates
	templates.forEach((templ) => templ.write(prop_root));

	return Object.freeze([...prop_root.childNodes]);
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
		return `<div _$node="${
			this.queue.length - 1
		}" style="display: none"></div>`;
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
			if (!_$.is(res)) {
				res = _$`${res}`;
			}
			this.replaceWith(...res); // bind to the original promise element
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

seal_property(_$, "is", function (elem) {
	return Array.isArray(elem) && elem.every((n) => n instanceof Node);
});

// COMPONENT WRAPPER

/**
 * This function is a decorator that allows creating states in your vanilla js function.
 * Use this to access states directly and the special property this._$$_render() to trigger a rerender.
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
 * @param {function(object)} fun any function that returns a templateable instance.
 * @returns {function(object)} the function decorated to enable states.
 * Call with context _$$.state() to define a state from parent.
 */
function _$$(fun) {
	if (typeof fun !== "function") {
		throw new Error("_$$ needs to decorate a function");
	}

	function wrapper(...args) {
		// state can be passed as context, if now create a new one
		const state = this instanceof _$$ ? this : _$$.state();
		const start_comment = document.createComment("");
		const end_comment = document.createComment("");
		let is_rendering = false;

		function after_eval(new_render) {
			if (!(_$.is(new_render))) {
				throw new Error("Components need to return a list of Nodes");
			}
			// attach to DOM
			replace_between(start_comment, end_comment, new_render);
			// post render actions
			let done = undefined;
			if (state._$$_post_render) {
				done = state._$$_post_render();
				delete state._$$_post_render;
			}
			fun_then(done, () => {
				is_rendering = false;
			});
		}

		// schedule render
		function schedule_render() {
			if (!is_rendering) {
				is_rendering = true;
				queueMicrotask(() =>
					fun_then(fun.call(state, ...args), after_eval)
				);
			}
		}

		// attach the rereder to the state and run in on the microqueue
		seal_property(state, "_$$_render", schedule_render);

		return Object.freeze([
			start_comment,
			new HTMLPromise(schedule_render),
			end_comment,
		]);
	}
	return wrapper;
}

function replace_between(start_comment, end_comment, new_render) {
	// iterate through siblings and remove them
	let next_sibling = start_comment.nextSibling;
	while (next_sibling !== end_comment) {
		if (!next_sibling) {
			throw new Error("Rendering component detatched from DOM");
		}
		const cur_node = next_sibling;
		next_sibling = cur_node.nextSibling;
		cur_node.remove();
	}
	// attach the new elements
	start_comment.after(...new_render);
}

seal_property(_$$, "state", function (obj = {}) {
	obj._$$_render = function () {
		throw new Error("State not yet initialised");
	};
	return Object.setPrototypeOf(obj, _$$.prototype);
});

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
 * @template T, W
 * @param {function(W)} serve_page function that opens the pages
 * @param {function(object): W} get_page pass popstate event or "restore" and get the current page - read the url pathname if left undefined
 * @param {function(W): [object, string, string | URL | null]} put_page put a new page in the browser - argument of serve_page if left undefined
 * @returns {function(W, string)}
 */
function router(
	serve_page,
	get_page = () => globalThis.location.pathname.slice(1),
	put_page = (page) => [{}, "", page],
) {
	console.debug("Using _$ browser");

	globalThis.addEventListener("popstate", function (event) {
		serve_page(get_page(event));
	});

	return (page, call_type) => {
		setTimeout(() => {
			if (call_type === "restore") {
				page = get_page("restore") || page;
			}
			if (call_type === "replace") {
				history.replaceState(...put_page(page));
			} else {
				history.pushState(...put_page(page));
			}
			serve_page(page);
		}, 0);
	};
}

function onload(fun) {
	document.addEventListener("DOMContentLoaded", fun);
}

// CSS

class CSSobj {
	constructor(elem) {
		if (!(elem instanceof Element)) {
			throw new Error("Can only wrap an Element");
		}
		this.elem = elem;
	}

	css(obj_css) {
		// first freeze the value that are going to be set
		const n_style = this.inlineStyle;
		const n_computed_style = this.computedStyle;
		for (const key in obj_css) {
			if (!(key in n_style)) {
				this.elem.style[key] = n_computed_style[key];
			}
		}
		// then set the value, this allows css animations to kick in
		Object.assign(this.elem.style, obj_css);
	}

	cssFinished() {
		const n_style = this.inlineStyle;
		const n_computed_style = this.computedStyle;
		for (const key in n_style) {
			if (n_style[key] != n_computed_style[key]) {
				return false;
			}
		}
		return true;
	}

	cssFreeze() {
		const n_computed_style = this.computedStyle;
		for (const key of Object.keys(this.inlineStyle)) {
			this.elem.style[key] = n_computed_style[key];
		}
	}

	transitionEnd(fun) {
		if (this.cssFinished()) {
			setTimeout(fun, 0);
		} else {
			this.elem.addEventListener("transitionend", fun, { once: true });
		}
	}

	get inlineStyle() {
		const style = this.elem.style;
		const css_obj = {};
		for (const name of style) {
			const value = style.getPropertyValue(name);
			if (value !== "") {
				css_obj[name] = value;
			}
		}
		return css_obj;
	}

	get computedStyle() {
		return globalThis.getComputedStyle(this.elem);
	}
}

/**
 * This function is used for interactig with the (mostly inline) CSS of Elements.
 *
 * 1. css_obj is an object => override the current style with the provided one;
 * 2. css_obj is "freeze" => freeze the current css attributes;
 * 3. css_obj is "finished" => return true if any css animation has finished;
 * 4. css_obj is "inline" => return the inline style;
 * 5. css_obj is "inline" => return the computed style;
 * 6. css_obj is a function => use such function as a callback when css animations have finished.
 *
 * @param {Element} elem
 * @param {object | string | function} css_obj
 * @returns
 */
function CSS(elem, css_obj) {
	if (!elem) {
		return;
	}
	const css_elem = new CSSobj(elem);
	if (typeof css_obj === "object") {
		css_elem.css(css_obj);
	} else if (css_obj === "freeze") {
		css_elem.cssFreeze();
	} else if (css_obj === "finished") {
		return css_elem.cssFinished();
	} else if (css_obj === "inline") {
		return css_elem.inlineStyle;
	} else if (css_obj === "computed") {
		return css_elem.computedStyle;
	} else if (typeof css_obj === "function") {
		css_elem.transitionEnd(css_obj);
	} else {
		throw new Error(`${css_obj} not recognized`);
	}
}

// MISC

_$.is_promise = function (obj) {
	return obj instanceof Promise;
};

function fun_then(obj, fun) {
	return _$.is_promise(obj) ? obj.then(fun) : fun(obj);
}

// EXPORT

export { _$, _$$, CSS, onload, router };

seal_property(
	_$,
	"INFO",
	`VERSION: 1

FUNCTIONS:
_$
_$$
CSS
onload
router

IMMUTABLE PROPERTIES:
_$$.state
_$.is
_$.INFO

MUTABLE PROPERTIES:
_$.is_promise
`,
);

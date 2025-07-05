const creationSymbol = Symbol("creation");

// STANDARD SELECTORS

class jsPlus extends _$ {
	/**
	 * Main class, save an iterable of Element values into an object and use methods on them.
	 * To iterate over the value treat this as an iterator.
	 *
	 * @param {Iterable<Element>} iterable
	 */
	constructor(iterable) {
		super(creationSymbol);

		let i = 0;
		for (const elem of iterable) {
			if (elem instanceof Element) {
				this[i++] = elem;
			}
		}
		this.length = i;
		Object.freeze(this);
	}

	// ITERATOR METHODS

	iter() {
		return Iterator.from(this);
	}

	*[Symbol.iterator]() {
		for (let i = 0; i < this.length; i++) {
			yield this[i];
		}
	}
}

// TEMPLATE CLASS

/**
 * These elements will be replaced by the html elements once they are attached to the DOM.
 * Doing so removes the edge where a promise is being fulfilled and
 * replaces a 0-level html element (held in JS and not attached to the DOM)
 */

class HTMLPromise extends HTMLElement {
	#after_render;

	constructor(after_render) {
		super();
		this.#after_render = after_render;
		this.style.setProperty("display", "contents", "important");
		Object.freeze(this);
	}

	connectedCallback() {
		this.#after_render();
	}

	static from_promise(promise, after_promise) {
		function _after_render() {
			promise.then((res) => {
				res = res instanceof _$ ? res : _$`${res}`;
				this.append(...res);
				after_promise?.(res);
			});
		}
		return new this(_after_render);
	}
}
customElements.define("html-promise", HTMLPromise);

/**
 * Custom templating engine. Plain text gets converted to an html element.
 * If the objects passed to ${...} are html element, they are kept as is, otherwise they get converted to strings.
 * Falsy objects are skipped.
 * You can also pass promises, these will be iteratively rendered using this template once the element is attached to the DOM.
 * A function "after_promise" will be triggered if attached to a promise.
 *
 * The result of a promise will be contained into a custom element called html-promise
 *
 * @param {Array<string>} strings
 * @param  {any} values
 * @returns {_$}
 */
function _$(strings, ...values) {
	if (strings === creationSymbol) {
		return;
	}

	// html elements are replaced by placehoder and kept here
	const queue_jsplus = [];
	const queue_events = [];
	const queue_css = [];
	const queue_ref = [];

	// strings are added as-is
	const string_elements = [];
	for (let i = 0; i < values.length; i++) {
		string_elements.push(strings[i]);
		// flatten the array if nested and filter out falsy values
		[values[i]]
			.flat(Infinity)
			.filter((e) => e)
			.forEach((value) => {
				if (is_promise(value)) {
					value = _$_proc_promise.read(value);
				}
				if (value instanceof _$) {
					value = _$_proc_jsplus.read(value, queue_jsplus);
				} else if (string_elements.at(-1).endsWith("_$on=")) {
					value = _$_proc_events.read(value, queue_events);
				} else if (string_elements.at(-1).endsWith("_$css=")) {
					value = _$_proc_css.read(value, queue_css);
				} else if (string_elements.at(-1).endsWith("_$ref=")) {
					value = _$_proc_ref.read(value, queue_ref);
				}

				string_elements.push(value);
			});
	}
	string_elements.push(strings[strings.length - 1]);

	const prop_root = document.createElement("div");
	prop_root.innerHTML = string_elements.join("");

	_$_proc_jsplus.write(prop_root, queue_jsplus);
	_$_proc_events.write(prop_root, queue_events);
	_$_proc_css.write(prop_root, queue_css);
	_$_proc_ref.write(prop_root, queue_ref);

	return new jsPlus(prop_root.children);
}

const _$_proc_promise = {
	read(value) {
		return new jsPlus([HTMLPromise.from_promise(value)]);
	},
};

const _$_proc_jsplus = {
	read(value, queue_jsplus) {
		queue_jsplus.push(value);
		return `<div _$template="${
			queue_jsplus.length - 1
		}" style="display: none"></div>`;
	},
	write(prop_root, queue_jsplus) {
		prop_root
			.querySelectorAll("[_\\$template]")
			.forEach((elem) => {
				const n = elem.getAttribute("_$template");
				elem.replaceWith(...queue_jsplus[n]);
			});
	},
};

const _$_proc_events = {
	read(value, queue_events) {
		queue_events.push(value);
		return `"${queue_events.length - 1}"`;
	},
	write(prop_root, queue_events) {
		prop_root
			.querySelectorAll("[_\\$on]")
			.forEach((elem) => {
				const n = elem.getAttribute("_$on");
				const events = queue_events[n];
				for (const e_type in events) {
					elem.addEventListener(e_type, events[e_type]);
				}
				elem.removeAttribute("_$on");
			});
	},
};

const _$_proc_css = {
	read(value, queue_css) {
		queue_css.push(value);
		return `"${queue_css.length - 1}"`;
	},
	write(prop_root, queue_css) {
		prop_root
			.querySelectorAll("[_\\$css]")
			.forEach((elem) => {
				const n = elem.getAttribute("_$css");
				const style_obj = queue_css[n];
				Object.assign(elem.style, style_obj);
				elem.removeAttribute("_$css");
			});
	},
};

const _$_proc_ref = {
	read(value, queue_ref) {
		queue_ref.push(value);
		return `"${queue_ref.length - 1}"`;
	},
	write(prop_root, queue_ref) {
		prop_root
			.querySelectorAll("[_\\$ref]")
			.forEach((elem) => {
				const n = elem.getAttribute("_$ref");
				const ref_obj = queue_ref[n];
				ref_obj.get = elem;
				elem.removeAttribute("_$ref");
			});
	},
};

function replaceWith(source, target) {
	if (source.length === 1) {
		source[0].replaceWith(...new jsPlus(target));
		return;
	} else if (source.length > 1) {
		const unique_parents = new Set();
		for (const e of source) {
			if (e.parentNode) {
				unique_parents.add(e.parentNode);
			}
		}
		if (unique_parents.size === 1) {
			source[0].replaceWith(...new jsPlus(target));
			for (const n of source) {
				n.remove();
			}
			return;
		}
	}
	throw new Error("Cannot replace current elements");
}

// COMPONENT PART OF THE MODULE

class HTMLSentinel extends HTMLElement {
	#after_attach;

	constructor(after_attach) {
		super();
		this.#after_attach = after_attach;
		this.style.setProperty("display", "none", "important");
		Object.freeze(this);
	}

	connectedCallback() {
		this.#after_attach();
	}

	static from_render(render, after_attach) {
		function _after_attach() {
			after_attach(render, new jsPlus([this]));
			if (render.length) { // remove if any element gets rendered
				this.remove();
			}
		}
		const sentinel = new this(_after_attach);
		return new jsPlus([sentinel, ...render]);
	}
}
customElements.define("html-sentinel", HTMLSentinel);

/**
 * This function is a decorator that allows creating states in your vanilla js function.
 * Use this to access states directly and the special property this._$$_render() to trigger a rerender.
 * You can also pass a function to this._$$_render that accepts two variables, the current render and the new render.
 *
 * The result of a component function will be contained into an object called html-sentinel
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
 * @param {function(object)} fun any function that returns a jsPlus instance. The keyword state is reserved to states.
 * @returns {function(object)} the function decorated to enable states.
 */
function _$$(fun) {
	if (typeof fun !== "function") {
		throw new Error("_$$ needs to decorate a function");
	}

	function wrapper(...args) {
		// state can be passed as context, if now create a new one
		const state = this instanceof _$$ ? this : _$$.state();
		let last_render;

		// after rendering, when the new elements are attached, call the custom function
		function after_attach_dom(new_render, sentinel) {
			// the sentinel needs to be there only when there are no elements
			last_render = new_render.length ? new_render : sentinel;
			if (state._$$_post_render) {
				state._$$_post_render.call(new_render);
				delete state._$$_post_render;
			}
		}

		// create the html promise element after evaluating the component like function
		function after_eval(new_render) {
			if (!(new_render instanceof _$)) {
				throw new Error("Components need to return _$");
			}
			const res = HTMLSentinel.from_render(
				new_render,
				after_attach_dom,
			);
			if (last_render) {
				// second time render!
				replaceWith(last_render, res);
			}
			return res;
		}

		// attach the new component and running post actions
		function render_element() {
			const new_render = fun.call(state, ...args);
			return is_promise(new_render)
				? new_render.then(after_eval)
				: after_eval(new_render);
		}

		// attach the render function to the state - raise exception if the state has already been initialised
		Object.defineProperty(state, "_$$_render", {
			value: render_element,
			enumerable: false,
			configurable: false,
			writable: false,
		});

		return render_element();
	}
	return wrapper;
}

_$$.state = function () {
	return Object.setPrototypeOf({}, _$$.prototype);
};

// UTILITIES

// router

/**
 * Use the router as a decorator to your page opener. It will manage the browser history automatically.
 * Moreover, you can pass a new parameter to your page opener called call_type and override the history by setting it to "replace"
 * When call_type == "restore" (restore the page, say after a reload), the router would run get_page() (or read from the url).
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
_$.router = function (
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
			if (call_type == "restore") {
				page = get_page("restore") || page;
			}
			if (call_type == "replace") {
				history.replaceState(...put_page(page));
			} else {
				history.pushState(...put_page(page));
			}
			serve_page(page);
		}, 0);
	};
};

_$.onload = function (fun) {
	document.addEventListener("DOMContentLoaded", fun);
};

// css

class CSSobj {
	constructor(elem) {
		if (!(elem instanceof Element)) {
			throw new Error("Can only wrap an Element");
		}
		this[0] = elem;
	}

	css(obj_css) {
		// first freeze the value that are going to be set
		const n_style = this.inlineStyle;
		const n_computed_style = this.computedStyle;
		for (const key in obj_css) {
			if (!(key in n_style)) {
				this[0].style[key] = n_computed_style[key];
			}
		}
		// then set the value, this allows css animations to kick in
		Object.assign(this[0].style, obj_css);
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
			this[0].style[key] = n_computed_style[key];
		}
	}

	transitionEnd(fun) {
		if (this.cssFinished()) {
			setTimeout(fun.call(this[0]), 0);
		} else {
			this[0].addEventListener("transitionend", fun, { once: true });
		}
	}

	get inlineStyle() {
		const style = this[0].style;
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
		return globalThis.getComputedStyle(this[0]);
	}
}

_$.c = function (elem, css_obj) {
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
};

// events

_$.e = function (elem, event_type, event_name, options) {
	if (!elem) {
		return;
	}
	if (event_type === "triggerUp") {
		elem.dispatchEvent(new Event(event_name, { bubbles: true }));
	} else if (event_type === "trigger") {
		elem.dispatchEvent(new Event(event_name, options));
	} else {
		throw new Error(`${event_type} not recognized`);
	}
};

// misc

function is_promise(obj) {
	return typeof obj?.then === "function";
}

function is_iterable(obj) {
	return typeof obj?.[Symbol.iterator] === "function";
}

// EXPORT

// _$.router, _$.onload, _$$.state

_$.fn = jsPlus.prototype;

export { _$, _$$ };

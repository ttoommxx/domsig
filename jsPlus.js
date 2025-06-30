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
			this[i++] = elem;
		}
		Object.defineProperty(this, "length", {
			value: i,
			enumerable: false,
		});
		Object.freeze(this);
	}

	// safe methods for working with html sentinels and html promises

	iterInter() {
		return Iterator.from(this)
			.filter((n) =>
				!(n instanceof HTMLSentinel) && !(n instanceof HTMLPromise)
			);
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

	map(fun) {
		return $$(this.iter().map(fun));
	}

	flatMap(fun) {
		return $$(this.iter().flatMap(fun));
	}

	filter(fun) {
		return $$(this.iter().filter(fun));
	}

	unique() {
		return $$(new Set(this));
	}

	// QUERIES

	$(query) {
		return this.map((n) => n.querySelector(query));
	}

	$$(query) {
		return this.flatMap((n) => n.querySelectorAll(query));
	}

	// EVENTS

	on(event_name, handler, options) {
		this.iterInter().forEach((n) =>
			n.addEventListener(event_name, handler, options)
		);
		return this;
	}

	once(event_name, handler) {
		this.iterInter().forEach((n) =>
			n.addEventListener(event_name, handler, { once: true })
		);
		return this;
	}

	off(event_name, handler, options) {
		this.iterInter().forEach((n) =>
			n.removeEventListener(event_name, handler, options)
		);
		return this;
	}

	trigger(event_name, options) {
		this.iterInter().forEach((n) =>
			n.dispatchEvent(new Event(event_name, options))
		);
		return this;
	}

	triggerUp(event_name) {
		this.iterInter().forEach((n) =>
			n.dispatchEvent(new Event(event_name, { bubbles: true }))
		);
		return this;
	}

	// ANIMATIONS

	css(obj_css) {
		const obj_keys = Object.keys(obj_css);
		this.iterInter().forEach((n) => {
			// first freeze the value that are going to be set
			const $n = $(n);
			const n_style = $n.inlineStyle;
			const n_computed_style = $n.computedStyle;
			for (const key of obj_keys) {
				if (!(key in n_style)) {
					n.style[key] = n_computed_style[key];
				}
			}
			// then set the value, this allows css animations to kick in
			Object.assign(n.style, obj_css);
		});
		return this;
	}

	transitionEndAll(fun) {
		const iter_elements = this.iterInter();
		function iterNext() {
			const iterObj = iter_elements.next();
			if (iterObj.done) {
				fun();
			} else {
				$(iterObj.value).once("transitionend", iterNext);
			}
		}
		iterNext();
		return this;
	}

	cssFreeze() {
		this.iterInter().forEach((n) => {
			const $n = $(n);
			const n_computed_style = $n.computedStyle;
			for (const key of Object.keys($n.inlineStyle)) {
				n.style[key] = n_computed_style[key];
			}
		});
		return this;
	}

	// CONVENIENCE METHODS

	addRef(link, name = "get") {
		link[name] = this;
		return this;
	}

	addClass(cls) {
		this.iterInter().forEach((n) => n.classList.add(cls));
		return this;
	}

	removeClass(cls) {
		this.iterInter().forEach((n) => n.classList.remove(cls));
		return this;
	}

	// FAMILY

	parents() {
		return this.map((n) => n.parentNode);
	}

	children() {
		return this.flatMap((n) => n.children);
	}

	level() {
		return this.parents().children();
	}

	siblings() {
		const cur_elements = new Set(this);
		return this.level().filter((n) => !cur_elements.has(n));
	}

	// array like

	sort(fun) {
		return $$(Array.from(this).sort(fun));
	}

	at(i) {
		if (i < 0) {
			i += this.length;
		}
		return $(this[i]);
	}

	slice(i, j) {
		if (i < 0) {
			i += this.length;
		}
		if (j === undefined) {
			j = this.length;
		} else if (j < 0) {
			j += this.length;
		}
		const new_elems = [];
		for (; i < j; i++) {
			new_elems.push(this[i]);
		}
		return $$(new_elems);
	}

	// DOM MANIPULATION

	add(elem) {
		return $$([...this, ...$$(elem)]);
	}

	contains(elem) {
		const this_set = new Set(this);
		return $$(elem)
			.iter()
			.every((n) => this_set.has(n));
	}

	remove() {
		this.iter().forEach((n) => n.remove());
		return this;
	}

	empty() {
		this.children().remove();
		return this;
	}

	replaceWith(elem) {
		if (this.length === 1) {
			this[0].replaceWith(...$$(elem));
		} else if (this.length > 1 && this.parents().unique().length === 1) {
			this[0].replaceWith(...$$(elem));
			this.remove();
		} else {
			throw new Error("Cannot replace current elements");
		}
		return this;
	}

	html(html) {
		assert_one_elem(this);
		if (typeof html === "string") {
			this[0].innerHTML = html;
			return this;
		} else if (html === undefined) {
			return this[0].innerHTML;
		}
	}

	append(elem) {
		assert_one_elem(this);
		this[0].append(...$$(elem));
		return this;
	}

	prepend(elem) {
		assert_one_elem(this);
		this[0].prepend(...$$(elem));
		return this;
	}

	appendTo(elem) {
		$$(elem).append(this);
		return this;
	}

	prependTo(elem) {
		$$(elem).prepend(this);
		return this;
	}

	after(elem) {
		assert_one_elem(this);
		this[0].after(...$$(elem));
		return this;
	}

	before(elem) {
		assert_one_elem(this);
		this[0].before(...$$(elem));
		return this;
	}

	insertAfter(elem) {
		$$(elem).after(this);
		return this;
	}

	insertBefore(elem) {
		$$(elem).before(this);
		return this;
	}

	// Special methods

	get inlineStyle() {
		assert_one_elem(this);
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
		assert_one_elem(this);
		return globalThis.getComputedStyle(this[0]);
	}

	// if name and value, set the attribute. If value is undefined return the attribute and if value is falsy remove the attribute
	attr(name, value) {
		assert_one_elem(this);
		if (!name) {
			return this[0].attributes;
		} else if (value) {
			this[0].setAttribute(name, value);
		} else if (value === undefined) {
			return this[0].getAttribute(name);
		} else {
			// value falsy but not undefined
			this[0].removeAttribute(name);
		}
	}
}

/**
 * Return the result of a query applied to document or query_of when the argument is passed.
 * If query is an Element, the node is wrapped and returned
 *
 * @param {string | Element | _$} query
 * @returns {_$}
 */
function $(query) {
	if (query instanceof _$ && query.length <= 1) {
		return query;
	}
	let res = undefined;
	if (query instanceof _$) {
		res = query[0];
	} else if (typeof query === "string") {
		res = document.querySelector(query);
	} else if (query instanceof Element) {
		res = query;
	}
	return new jsPlus(res ? [res] : []);
}

/**
 * Return the result of a query applied to document or query_of when the argument is passed.
 * If query is an iterable, the elements are filetered by Element.
 *
 * @param {string | Element | Iterable | _$} query
 * @returns {_$}
 */
function $$(query) {
	if (query instanceof _$) {
		return query;
	}
	let res = [];
	if (typeof query === "string") {
		res = document.querySelectorAll(query);
	} else if (is_iterable(query)) {
		res = Iterator.from(query).filter((n) => n instanceof Element);
	} else if (query instanceof Element) {
		res = [query];
	}
	return new jsPlus(res);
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
		const _after_render = () => {
			promise.then((res) => {
				res = res instanceof _$ ? res : _$`${res}`;
				elem.append(res);
				after_promise?.(res);
			});
		};
		const elem = $(new this(_after_render));
		return elem;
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
	const queue = [];
	const new_id = () => `_${queue.length}-${get_random_id()}`;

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
					value = HTMLPromise.from_promise(value);
				}
				if (value instanceof _$) {
					const id = new_id();
					queue.push([id, value]);
					value = `<div id="${id}" style="display: none"></div>`;
				}
				string_elements.push(value);
			});
	}
	string_elements.push(strings[strings.length - 1]);
	// add back the jquery elements via shadow root to make a tree
	const prop_root = $(document.createElement("div")).html(
		string_elements.join(""),
	);
	queue.forEach(([id, value]) => {
		prop_root.$(`#${id}`).replaceWith(value);
	});
	return prop_root.children();
}

// component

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
		const _after_attach = function () {
			after_attach(render, $(this));
			if (render.length) { // remove if any element get rendered
				this.remove();
			}
		};
		const sentinel = $(new this(_after_attach));
		return sentinel.add(render);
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
 * 		return _$`
 * 		${
 * 		_$`<p>Click to increment</p>`.on("click", () => {
 * 			this.count++;
 * 			this._$$_render();
 * 		})
 * 		}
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
 * 		return _$`
 * 		${_$`
 * 			<p>Click to increment</p>
 * 		`.on("click", function() {
 * 				child_state.count += 1
 * 				child_state._$$_render();
 * 			})
 * 		}
 * 		${DisplayCount.call(child_state)}
 * 		`;
 * 	}
 *
 * @param {function(object)} fun any function that returns a jsPlus instance. The keyword state is reserved to states.
 * @returns {function(object)} the function decorated to enable states.
 */
function _$$(fun) {
	if (fun === creationSymbol) {
		return;
	}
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
			assert(
				new_render instanceof _$,
				"Components need to return _$",
			);
			const res = HTMLSentinel.from_render(
				new_render,
				after_attach_dom,
			);
			last_render?.replaceWith(res); // second time render!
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

class State extends _$$ {
	constructor() {
		super(creationSymbol);
	}

	_$$_render() {
		throw new Error("Instance not initialised");
	}
}

_$$.state = function () {
	return new State();
};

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

// utilities

function assert_one_elem(elem) {
	if (elem.length === 0) {
		throw new Error("No elements");
	}
	if (elem.length > 1) {
		throw new Error("Multiple elements");
	}
}

function get_random_id() {
	return `${new Date().getTime()}${
		Math.random().toString(36).substring(2, 9)
	}`;
}

function is_promise(obj) {
	return typeof obj?.then === "function";
}

function is_iterable(obj) {
	return typeof obj?.[Symbol.iterator] === "function";
}

function assert(condition, message) {
	if (!condition) {
		throw new Error(message);
	}
}

// EXPORT

// _$.router, _$.onload, _$$.state

_$.fn = jsPlus.prototype;

export { $, $$, _$, _$$ };

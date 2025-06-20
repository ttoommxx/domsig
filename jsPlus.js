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
		this.iter().forEach((n) =>
			n.addEventListener(event_name, handler, options)
		);
		return this;
	}

	off(event_name, handler, options) {
		this.iter().forEach((n) =>
			n.removeEventListener(event_name, handler, options)
		);
		return this;
	}

	trigger(event_name, options) {
		this.iter().forEach((n) =>
			n.dispatchEvent(new Event(event_name, options))
		);
		return this;
	}

	// ANIMATIONS

	css(obj_css) {
		const obj_keys = Object.keys(obj_css);
		this.iter().forEach((n) => {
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
		const iterElements = this.iter();
		function iterNext() {
			const iterObj = iterElements.next();
			if (iterObj.done) {
				fun();
			} else {
				iterObj.value.addEventListener("transitionend", iterNext, {
					once: true,
				});
			}
		}
		iterNext();
		return this;
	}

	cssFreeze() {
		this.iter().forEach((n) => {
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
		this.iter().forEach((n) => n.classList.add(cls));
		return this;
	}

	removeClass(cls) {
		this.iter().forEach((n) => n.classList.remove(cls));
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
		return $$(chain(this.iter(), $$(elem)));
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
		} else if (this.parents().unique().length === 1) {
			// if they are siblings, put before and then remove
			this.at(0).before(elem);
			this.remove();
		} else {
			throw new Error("Neither one element, nor siblings");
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

	andThen(fun) {
		return fun.call(this);
	}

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
 * If query is an Element, the element is wrapped and returned
 *
 * @param {string | Element | _$} query
 * @returns {_$}
 */
function $(query) {
	if (query instanceof _$ && query.length <= 1) {
		return query;
	}
	let res;
	if (query instanceof _$) {
		res = query[0];
	} else if (typeof query === "string") {
		res = document.querySelector(query);
	} else if (query instanceof Element) {
		res = query;
	} else {
		res = undefined;
	}
	return new jsPlus(res ? [res] : []);
}

/**
 * Return the result of a query applied to document or query_of when the argument is passed.
 * If query is an NodeList, the element is wrapped and returned.
 *
 * @param {string | Element | Iterable | _$} query
 * @returns {_$}
 */
function $$(query) {
	if (query instanceof _$) {
		return query;
	}
	let res;
	if (typeof query === "string") {
		res = document.querySelectorAll(query);
	} else if (is_iterable(query)) {
		res = Iterator.from(query).filter((n) => n instanceof Element);
	} else if (query instanceof Element) {
		res = [query];
	} else {
		res = [];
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
	constructor() {
		super();
	}
	connectedCallback() {
		this.promise.then((res) => {
			// render iteratively
			res = _$`${res}`;
			$(this).replaceWith(res).remove();
			res.trigger("after_promise");
		});
	}
}
customElements.define("html-promise", HTMLPromise);

/**
 * Custom templating engine. Plain text gets converted to an html element.
 * If the objects passed to ${...} are html element, they are kept as is, otherwise they get converted to strings.
 * Falsy objects are skipped.
 * You can also pass promises, these will be iteratively rendered using this template once the element is attached to the DOM. A custom event "$rPromise" will be triggered after the element has been attached.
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
					// turn promises into html-promise elements
					const promise = value;
					value = document.createElement("html-promise");
					value.style.display = "none";
					value.promise = promise;
					value = $(value);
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

// router

/**
 * Use the router as a decorator to your page opener. It will manage the browser history automatically.
 * Moreover, you can pass a new parameter to your page opener called call_type and override the history by setting it to "replace"
 * When call_type == "restore" (restore the page, say after a reload), the router would run get_page() (or read from the url).
 * In this case, page will be used if get_page is falsy.
 *
 * @template T, W
 * @param {function(W): T} serve_page function that opens the pages
 * @param {function(object): W} get_page pass popstate event or "restore" and get the current page - read the url pathname if left undefined
 * @param {function(W): [object, string, string | URL | null]} put_page put a new page in the browser - argument of serve_page if left undefined
 * @returns {function(W, string): T}
 */
_$.router = function (
	serve_page,
	get_page = () => globalThis.location.pathname.slice(1),
	put_page = (page) => [{}, "", page],
) {
	console.debug("Using jsPlus browser");

	document.addEventListener("popstate", function (event) {
		serve_page(get_page(event));
	});

	return (page, call_type) => {
		if (call_type == "restore") {
			page = get_page("restore") || page;
		}
		if (call_type == "replace") {
			history.replaceState(...put_page(page));
		} else {
			history.pushState(...put_page(page));
		}
		return serve_page(page);
	};
};

// component

/**
 * This function is a decorator that allows creating states in your vanilla js function.
 * Use this to access states directly and the special property this.$render() to trigger a rerender.
 * You can also pass a function to this.$render that accepts two variables, the current render and the new render.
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
 * 				child_state.$render();
 * 			})
 * 		}
 * 		${DisplayCount({state: child_state})}
 * 		`;
 * 	}
 *
 * @param {function(object)} fun any function that returns a jsPlus instance. The keyword state is reserved to states.
 * @returns {function(object)} the function decorated to enable states.
 */
function _$$(fun) {
	if (fun === creationSymbol) {
		return;
	} else if (typeof fun !== "function") {
		throw new Error("_$$ needs to decorate a function");
	}

	function wrapper(kwargs) {
		const state = kwargs?.state ?? _$$.state();
		assert(
			state instanceof _$$,
			"You can only pass a state to the state property",
		);
		function exec_fun() {
			const res = fun.call(state, kwargs);
			assert(
				res instanceof _$,
				"Return value is not an instance of jsPlus",
			);
			return res;
		}

		let last_render = exec_fun();
		Object.defineProperty(state, "$render", {
			value: function (swapper = (lr, nr) => lr.replaceWith(nr)) {
				const new_render = exec_fun();
				const res = swapper(last_render, new_render);
				last_render = new_render;
				return res;
			},
			enumerable: false,
			configurable: false,
			writable: false,
		});
		return last_render;
	}
	return wrapper;
}

class State extends _$$ {
	constructor() {
		super(creationSymbol);
	}

	$render() {
		throw new Error("Instance not initialised");
	}
}

_$$.state = function () {
	return new State();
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

function* chain(...values) {
	for (const iter of values) {
		yield* iter;
	}
}

function assert(condition, message) {
	if (!condition) {
		throw new Error(message);
	}
}

// EXPORT

// _$.router, _$$.state

_$.fn = jsPlus.prototype;

export { $, $$, _$, _$$ };

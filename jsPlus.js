// STANDARD SELECTORS

class jsPlus {
	/**
	 * Main class, save an iterable of Element values into an object and use methods on them.
	 * To iterate over the value treat this as an iterator.
	 *
	 * @param {Iterable<Element>} iterable
	 */
	constructor(iterable) {
		let i = 0;
		for (const elem of iterable) {
			this[i++] = elem;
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
		this.iter().forEach((n) => n.dispatchEvent(new Event(event_name, options)));
		return this;
	}

	// ANIMATIONS

	css(obj_css) {
		const obj_keys = Object.keys(obj_css);
		this.iter().forEach((n) => {
			// first freeze the value that are going to be set
			const $n = $(n);
			const n_style = $n.inlineStyle();
			const n_computed_style = $n.computedStyle(n);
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
			const n_computed_style = $n.computedStyle();
			for (const key of Object.keys($n.inlineStyle())) {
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
		if (j < 0) {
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
		} else if (this.parents().length === 1) {
			// if they are siblings, put before and then remove
			this.first().before(elem);
			this.remove();
		} else {
			throw new Error("Neither one element, nor siblings");
		}
		return this;
	}

	html(html) {
		if (typeof html === "string") {
			if (this.length === 1) {
				this[0].innerHTML = html;
			} else {
				throw new Error("Multiple elements");
			}
			return this;
		} else if (html === undefined && this.length === 1) {
			return this[0].innerHTML;
		} else {
			throw new Error("Multiple elements");
		}
	}

	append(elem) {
		if (this.length === 1) {
			this[0].append(...$$(elem));
		} else {
			throw new Error("Multiple elements");
		}
		return this;
	}

	prepend(elem) {
		if (this.length === 1) {
			this[0].prepend(...$$(elem));
		} else {
			throw new Error("Multiple elements");
		}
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
		if (this.length === 1) {
			this[0].after(...$$(elem));
		} else {
			throw new Error("Multiple elements");
		}
		return this;
	}

	before(elem) {
		if (this.length === 1) {
			this[0].before(...$$(elem));
		} else {
			throw new Error("Multiple elements");
		}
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
		return fun(this);
	}

	inlineStyle() {
		if (this.length === 1) {
			const style = this[0].style;
			const css_obj = {};
			for (const name of style) {
				const value = style.getPropertyValue(name);
				if (value !== "") {
					css_obj[name] = value;
				}
			}
			return css_obj;
		} else {
			throw new Error("Multiple elements");
		}
	}

	computedStyle() {
		if (this.length == 1) {
			return window.getComputedStyle(this[0]);
		} else {
			throw new Error("Multiple elements");
		}
	}

	// if name and value, set the attribute. If value is undefined return the attribute and if value is falsy remove the attribute
	attr(name, value) {
		if (this.length !== 1) {
			if (name && value) {
				this[0].setAttribute(name, value);
			} else if (name && value === undefined) {
				return this[0].getAttribute(name);
			} else if (name && !value) {
				this[0].removeAttribute(name);
			}
		} else {
			throw new Error("Multiple elements");
		}
	}
}

/**
 * Return the result of a query applied to document or query_of when the argument is passed.
 * If query is an Element, the element is wrapped and returned
 *
 * @param {string | Element | jsPlus} query
 * @returns {jsPlus}
 */
function $(query) {
	if (query instanceof jsPlus && query.length <= 1) {
		return query;
	}
	let res;
	if (query instanceof jsPlus) {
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
 * @param {string | Element | Iterable | jsPlus} query
 * @returns {jsPlus}
 */
function $$(query) {
	if (query instanceof jsPlus) {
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
			res = $$$`${res}`;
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
 * @param {[string]} strings
 * @param  {any} values
 * @returns {jsPlus}
 */
function $$$(strings, ...values) {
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
				}
				if (value instanceof jsPlus) {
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
		string_elements.join("")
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
 * @param {function(): W} get_page get the current page - read the url pathname if left undefined
 * @param {function(W): [object, string, string | URL | null]} put_page put a new page in the browser - argument of serve_page if left undefined
 * @returns {function(W, string): T}
 */
$.router = function (
	serve_page,
	get_page = () => window.location.pathname.slice(1),
	put_page = (page) => [{}, "", page]
) {
	console.debug("Using jsPlus browser");

	document.addEventListener("popstate", function () {
		serve_page(get_page());
	});

	return (page, call_type) => {
		if (call_type == "restore") {
			page = get_page() || page;
		}
		if (call_type == "replace") {
			history.replaceState(...put_page(page));
		} else {
			history.pushState(...put_page(page));
		}
		return serve_page(page);
	};
};

// utilities

$.isinstance = function (obj) {
	return obj instanceof jsPlus;
};

function get_random_id() {
	return `${new Date().getTime()}${Math.random().toString(36).substring(2, 9)}`;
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

// EXPORT

$.fn = jsPlus.prototype;

export { $, $$, $$$ };

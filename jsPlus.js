"use strict";

// STANDARD SELECTORS

class jsPlus {
	constructor(elem) {
		if (!is_iterator(elem)) {
			elem = [elem];
		}
		this.iterator = elem[Symbol.iterator]();
	}

	// ITERATOR METHODS

	iter() {
		return this[Symbol.iterator]();
	}

	*[Symbol.iterator]() {
		if (this.iterator) {
			yield* this.iterator;
		} else {
			for (let i = 0; i < this.length; i++) {
				yield this[i];
			}
		}
	}

	map(fun) {
		if (this.iterator) {
			this.iterator = this.iterator.map(fun);
			return this;
		} else {
			return new jsPlus(this.iter().map(fun));
		}
	}

	flatMap(fun) {
		if (this.iterator) {
			this.iterator = flatIter(this.iterator.map(fun));
			return this;
		} else {
			return new jsPlus(flatIter(this.iter().map(fun)));
		}
	}

	filter(fun) {
		if (this.iterator) {
			this.iterator = this.iterator.filter(fun);
			return this;
		} else {
			return new jsPlus(this.iter().filter(fun));
		}
	}

	coll() {
		if (this.iterator) {
			let i = 0;
			const iterElement = this.iterator.filter((n) => n instanceof Element);
			for (const n of new Set(iterElement)) {
				this[i++] = n;
			}
			this.length = i;
			delete this.iterator;
			Object.freeze(this);
		}
		return this;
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
		this.iter().forEach((n) => Object.assign(n.style, obj_css));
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

	stop() {
		this.iter().forEach((n) =>
			Object.assign(n.style, new jsPlus(n).rawStyle())
		);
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
		this.coll(); // need to collect here otherwise we cannot take level
		const cur_elements = new Set(this);
		return this.level().filter((n) => !cur_elements.has(n));
	}

	first() {
		if (this.iterator) {
			this.iterator = this.iterator.take(1);
			return this;
		} else {
			return new jsPlus(this[0]);
		}
	}

	last() {
		if (this.iterator) {
			const last = undefined;
			this.iterator.forEach((n) => (last = n));
			return new jsPlus(last);
		} else {
			return new jsPlus(this[this.length - 1]);
		}
	}

	nth(i) {
		if (this.iterator) {
			this.iterator = this.iterator.drop(i).take(1);
			return this;
		} else {
			return new jsPlus(this[i]);
		}
	}

	// DOM MANIPULATION

	add(elem) {
		if (this.iterator) {
			this.iterator = chain(this.iterator, $$(elem));
			return this;
		} else {
			return new jsPlus(chain(this, $$(elem)));
		}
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
		this.coll();
		if (this.length === 1) {
			this[0].replaceWith(...$$(elem));
		}
		return this;
	}

	replaceSiblingsWith(elem) {
		this.coll();
		// if they have the same parents, add before and then remove them
		if (this.parents().coll().length === 1) {
			this.first().before($$(elem));
			this.remove();
		}
		return this;
	}

	html(html) {
		this.coll();
		if (html) {
			if (this.length === 1) {
				this[0].innerHTML = html;
			}
			return this;
		} else {
			if (this.length === 1) {
				return this[0].innerHTML;
			} else {
				return undefined;
			}
		}
	}

	append(elem) {
		this.coll();
		if (this.length === 1) {
			this[0].append(...$$(elem));
		}
		return this;
	}

	prepend(elem) {
		this.coll();
		if (this.length === 1) {
			this[0].prepend(...$$(elem));
		}
		return this;
	}

	appendTo(elem) {
		$(elem).append(this);
		return this;
	}

	prependTo(elem) {
		$(elem).prepend(this);
		return this;
	}

	after(elem) {
		this.coll();
		if (this.length === 1) {
			this[0].after(...$$(elem));
		}
		return this;
	}

	before(elem) {
		this.coll();
		if (this.length === 1) {
			this[0].before(...$$(elem));
		}
		return this;
	}

	insertAfter(elem) {
		$(elem).after(this);
		return this;
	}

	insertBefore(elem) {
		$(elem).before(this);
		return this;
	}

	// Special methods
	andThen(fun) {
		return fun(this);
	}

	style() {
		this.coll();
		if (this.length !== 1) {
			return undefined;
		}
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

	rawStyle(attr) {
		this.coll();
		if (this.length !== 1) {
			return undefined;
		}
		const computed_style = window.getComputedStyle(this[0]);
		if (attr) {
			return computed_style[attr];
		}
		return Object.fromEntries(
			Object.keys(this.style()).map((prop) => [prop, computed_style[prop]])
		);
	}

	// set the value to falsy non undefined to remove it
	attr(name, value) {
		this.coll();
		if (this.length !== 1) {
			return undefined;
		}
		if (value === undefined) {
			return this[0].getAttribute(name);
		} else if (value) {
			this[0].setAttribute(name, value);
		} else {
			this[0].removeAttribute(name);
		}
	}
}

/**
 * Return the result of a query applied to document or query_of when the argument is passed.
 * If query is an Element, the element is wrapped and returned
 *
 * @param {string | Iterable} query
 * @returns {jsPlus}
 */
function $(query) {
	if (typeof query === "string") {
		query = document.querySelector(query);
	}
	return new jsPlus(query).first();
}

/**
 * Return the result of a query applied to document or query_of when the argument is passed.
 * If query is an NodeList, the element is wrapped and returned.
 *
 * @param {string | Iterable} query
 * @returns {jsPlus}
 */
function $$(query) {
	if (typeof query === "string") {
		query = document.querySelectorAll(query);
	}
	return new jsPlus(query);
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
		const $this = new jsPlus(this);
		$this.promise.then((res) => {
			// render iteratively
			res = $$$`${res}`;
			$this.replaceWith(res).remove();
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
		flatIter(values[i])
			.filter((e) => e)
			.forEach((value) => {
				if (is_promise(value)) {
					// turn promises into html-promise elements
					const promise = value;
					value = document.createElement("html-promise");
					value.style.display = "none";
					value.promise = promise;
				}
				if (isValidElement(value)) {
					const id = new_id();
					queue.push([id, value]);
					value = `<div id="${id}" style="display: none"></div>`;
				}
				string_elements.push(value);
			});
	}
	string_elements.push(strings[strings.length - 1]);
	// add back the jquery elements via shadow root to make a tree
	const prop_root = new jsPlus(document.createElement("div")).html(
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

function get_random_id() {
	return `${new Date().getTime()}${Math.random().toString(36).substring(2, 9)}`;
}

function is_promise(obj) {
	return typeof obj?.then === "function";
}

function is_iterator(obj) {
	return typeof obj?.[Symbol.iterator] === "function";
}

function* flatIter(iter) {
	for (const n of iter) {
		if (is_iterator(n)) {
			yield* flatIter(n);
		} else {
			yield n;
		}
	}
}

function* chain(...iters) {
	for (const iter of iters) {
		yield* iter;
	}
}

// EXPORT

$.fn = jsPlus.prototype;

export { $, $$, $$$ };

"use strict";

// STANDARD SELECTORS

class jsPlus {
	constructor(elem) {
		if (elem instanceof jsPlus) {
			return elem;
		}
		let i = 0;
		if (elem instanceof Element) {
			this[i] = elem;
			i++;
		} else if (is_iterator(elem)) {
			// remove duplicate elements
			for (const n of new Set(elem)) {
				if (n instanceof Element) {
					this[i] = n;
					i++;
				}
			}
		}
		this.length = i;

		Object.freeze(this);
	}

	// PROXY OF THEH MAIN TWO OBJECTS
	$(query) {
		return this.map((n) => n.querySelector(query));
	}
	$$(query) {
		return this.flatMap((n) => n.querySelectorAll(query));
	}
	// EVENTS
	on(event_name, handler, options) {
		this.forEach((n) => n.addEventListener(event_name, handler, options));
		return this;
	}
	off(event_name, handler, options) {
		this.forEach((n) => n.removeEventListener(event_name, handler, options));
		return this;
	}
	trigger(event_name, options) {
		this.forEach((n) => n.dispatchEvent(new Event(event_name, options)));
		return this;
	}
	// ANIMATIONS
	css(obj_css) {
		this.forEach((n) => Object.assign(n.style, obj_css));
		return this;
	}
	transitionEndAll(fun) {
		const iterElements = this[Symbol.iterator]();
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
		this.forEach((n) => Object.assign(n.style, $(n).rawStyle()));
		return this;
	}
	// CONVENIENCE METHODS
	addRef(link, name = "get") {
		link[name] = this;
		return this;
	}
	addClass(cls) {
		this.forEach((n) => n.classList.add(cls));
		return this;
	}
	removeClass(cls) {
		this.forEach((n) => n.classList.remove(cls));
		return this;
	}
	// FAMILY
	parents() {
		return this.map((n) => n.parentNode);
	}
	children() {
		return this.flatMap((n) => n.childNodes);
	}
	level() {
		return this.parents().children();
	}
	siblings() {
		const cur_elements = new Set(this);
		return this.level().filter((n) => !cur_elements.has(n));
	}
	first() {
		return $(this[0]);
	}
	last() {
		return $(this[this.length - 1]);
	}
	nth(i) {
		return $(this[i]);
	}
	// DOM MANIPULATION
	add(elem) {
		return new jsPlus([...this, ...$$(elem)]);
	}
	contains(elem) {
		const this_set = new Set(this);
		for (const n in $$(elem)) {
			if (!this_set.has(n)) {
				return false;
			}
		}
		return true;
	}
	remove() {
		this.forEach((n) => n.remove());
		return this;
	}
	empty() {
		this.forEach((n) => $(n).children().remove());
		return this;
	}
	replaceWith(elem) {
		if (this.length === 1) {
			this[0].replaceWith(...$$(elem));
		}
		return this;
	}
	replaceSiblingsWith(elem) {
		// if they have the same parents, add before and then remove them
		if (this.parents().length === 1) {
			this.first().before($$(elem));
			this.remove();
		}
		return this;
	}
	html(html) {
		if (this.length === 1) {
			this[0].innerHTML = html;
		}
		return this;
	}
	append(elem) {
		if (this.length === 1) {
			this[0].append(...$$(elem));
		}
		return this;
	}
	prepend(elem) {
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
		if (this.length === 1) {
			this[0].after(...$$(elem));
		}
		return this;
	}
	before(elem) {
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
	forEach(fun) {
		for (let i = 0; i < this.length; i++) {
			fun(this[i]);
		}
	}
	map(fun) {
		const mapped = Array(this.length);
		for (let i = 0; i < this.length; i++) {
			mapped[i] = fun(this[i]);
		}
		return new jsPlus(mapped);
	}
	flatMap(fun) {
		const mapped = Array(this.length);
		for (let i = 0; i < this.length; i++) {
			mapped[i] = fun(this[i]);
		}
		return new jsPlus(mapped.flat(Infinity));
	}
	filter(fun) {
		const filts = [];
		this.forEach((n) => {
			if (fun(n)) {
				filts.push(n);
			}
		});
		return new jsPlus(filts);
	}
	*[Symbol.iterator]() {
		for (let i = 0; i < this.length; i++) {
			yield this[i];
		}
	}
	andThen(fun) {
		return fun(this);
	}
	style() {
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
 * @param {string | Element | NodeList} query
 * @returns {jsPlus}
 */
function $(query) {
	if (typeof query === "string") {
		query = document.querySelector(query);
	}
	return new jsPlus(query);
}

/**
 * Return the result of a query applied to document or query_of when the argument is passed.
 * If query is an NodeList, the element is wrapped and returned.
 *
 * @param {string | Element | NodeList} query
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

// EXPORT

$.fn = jsPlus.prototype;

export { $, $$, $$$ };

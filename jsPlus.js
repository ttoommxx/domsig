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
			for (const e of elem) {
				if (e instanceof Element) {
					this[i] = e;
					i++;
				}
			}
		}
		this.length = i;

		Object.freeze(this);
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

$.fn = jsPlus.prototype;

Object.assign($.fn, {
	// PROXY OF THEH MAIN TWO OBJECTS
	$: function (query) {
		const descs = [];
		this.forEach((n) => descs.push(n.querySelector(query)));
		return new jsPlus(descs);
	},
	$$: function (query) {
		const descs = [];
		this.forEach((n) => descs.push(...n.querySelectorAll(query)));
		return new jsPlus(descs);
	},
	// EVENTS
	on: function (event_name, handler, options) {
		this.forEach((n) => n.addEventListener(event_name, handler, options));
		return this;
	},
	off: function (event_name, handler, options) {
		this.forEach((n) => n.removeEventListener(event_name, handler, options));
		return this;
	},
	trigger: function (event_name, options) {
		this.forEach((n) => n.dispatchEvent(new Event(event_name, options)));
		return this;
	},
	// ANIMATIONS
	css: function (obj_css) {
		this.forEach((n) => Object.assign(n.style, obj_css));
		return this;
	},
	transitionEndAll: function (fun) {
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
	},
	stop: function () {
		this.forEach((n) => Object.assign(n.style, $(n).rawStyle()));
		return this;
	},
	// CONVENIENCE METHODS
	addRef: function (link, name = "get") {
		link[name] = this;
		return this;
	},
	addClass: function (cls) {
		this.forEach((n) => n.classList.add(cls));
		return this;
	},
	removeClass: function (cls) {
		this.forEach((n) => n.classList.remove(cls));
		return this;
	},
	// FAMILY
	parents: function () {
		const pares = [];
		this.forEach((n) => pares.push(n.parentNode));
		return new jsPlus(pares);
	},
	children: function () {
		const chils = [];
		this.forEach((n) => chils.push(...n.childNodes));
		return new jsPlus(chils);
	},
	siblings: function () {
		const cur_elements = new Set(this);
		const sibls = [];
		this.parents()
			.children()
			.forEach((m) => {
				if (!cur_elements.has(m)) {
					sibls.push(m);
				}
			});
		return new jsPlus(sibls);
	},
	add: function (elem) {
		const $this = this;
		$$(elem).forEach((n) => ($this[$this.length++] = n));
		return this;
	},
	// DOM MANIPULATION
	add: function (elem) {
		return new jsPlus([...this, ...$$(elem)]);
	},
	filter: function (fun) {
		const filts = [];
		this.forEach((n) => {
			if (fun(n)) {
				filts.push(n);
			}
		});
		return new jsPlus(filts);
	},
	remove: function () {
		this.forEach((n) => n.remove());
		return this;
	},
	empty: function () {
		this.forEach((n) => $(n).children().remove());
		return this;
	},
	replaceWith: function (elem) {
		if (this.length === 1) {
			this[0].replaceWith(...$$(elem));
		}
		return this;
	},
	html: function (html) {
		if (this.length === 1) {
			this[0].innerHTML = html;
		}
		return this;
	},
	append: function (elem) {
		if (this.length === 1) {
			this[0].append(...$$(elem));
		}
		return this;
	},
	prepend: function (elem) {
		if (this.length === 1) {
			this[0].prepend(...$$(elem));
		}
		return this;
	},
	appendTo: function (elem) {
		$(elem).append(this);
		return this;
	},
	prependTo: function (elem) {
		$(elem).prepend(this);
		return this;
	},
	after: function (elem) {
		if (this.length === 1) {
			this[0].after(...$$(elem));
		}
		return this;
	},
	before: function (elem) {
		if (this.length === 1) {
			this[0].before(...$$(elem));
		}
		return this;
	},
	insertAfter: function (elem) {
		$(elem).after(this);
		return this;
	},
	insertBefore: function (elem) {
		$(elem).before(this);
		return this;
	},
	// Special methods
	forEach: function (fun) {
		for (let i = 0; i < this.length; i++) {
			fun(this[i]);
		}
	},
	[Symbol.iterator]() {
		let i = -1;
		const length = this.length;
		const $this = this;
		return {
			next() {
				i++;
				return { value: $this[i], done: i == length };
			},
		};
	},
	andThen: function (fun) {
		return fun(this);
	},
	style: function () {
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
	},
	rawStyle: function (attr) {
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
	},
	attr: function (name, value) {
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
	},
});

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

export { $, $$, $$$ };

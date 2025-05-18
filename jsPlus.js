// STANDARD SELECTORS

/**
 * Return the result of a query applied to document or query_of when the argument is passed.
 * If query is an Element, the element is wrapped and returned
 *
 * @template {null | undefined | Element} T
 * @param {string | T} query
 * @param {undefined | Element} query_of
 * @returns {T}
 */
function $(query, query_of = document) {
	if (typeof query === "string") {
		query = query_of.querySelector(query);
	}
	assert(
		query == null || query instanceof Element,
		"Provide null, a string or an Element"
	);
	return $._(query);
}

/**
 * Return the result of a query applied to document or query_of when the argument is passed.
 * If query is an NodeList, the element is wrapped and returned.
 *
 * @template {null | undefined | NodeList} T
 * @param {string | T} query
 * @param {undefined | NodeList} query_of
 * @returns {T}
 */
function $$(query, query_of = document) {
	if (typeof query === "string") {
		query = query_of.querySelectorAll(query);
	}
	assert(query instanceof NodeList, "Provide a string or a NodeList");
	return $._(query);
}

/**
 * Wraps the element and returns it. Crashes if the element is not nullish, or an Element or a NodeList containing Elements only.
 *
 * @template {null | undefined | Element | NodeList} T
 * @param {T} elem
 * @returns {T}
 */
$._ = function (elem) {
	assertIsValid(elem);
	if (elem && !elem[$.DEF.p]) {
		if (elem instanceof NodeList) {
			assert(
				elem.values().every((e) => e instanceof Element),
				"NodeLists need to contain only Elements"
			);
		}
		elem[$.DEF.p] = new Proxy(elem, pipes_handler);
		elem[$.DEF.f] = new Proxy(elem, functions_handler);
	}
	return elem;
};

$.DEF = {
	p: "p",
	q: "q",
	f: "f",
};

/**
 * Delete proxies from an element. Crashes if the element is not acceptable.
 *
 * @param {null | undefined | Element | NodeList} elem
 */
$.del = function (elem) {
	assertIsValid(elem);
	if (elem && elem[$.DEF.p]) {
		delete elem[$.DEF.p];
		delete elem[$.DEF.f];
	}
};

// internal utilities

function isValidElement(elem) {
	return elem == null || elem instanceof Element || elem instanceof NodeList;
}

function assertIsValid(elem) {
	assert(
		isValidElement(elem),
		"Element is neiter nullish, not a Element, nor a NodeList, nor an HTMLCollection"
	);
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
		const $this = $(this);
		$this.promise.then((res) => {
			// render iteratively
			res = $$$`${res}`;
			$this[$.DEF.p].replaceWith(res).remove();
			res[$.DEF.p].trigger("after_promise");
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
 * @returns {null | undefined | Element | NodeList}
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
	const prop_root = $(document.createElement("div"));
	prop_root.innerHTML = string_elements.join(""); // append to prop root
	queue.forEach(([id, value]) => {
		prop_root[$.DEF.p].$(`#${id}`).replaceWith(value);
	});
	const children = prop_root[$.DEF.p].children()[$.DEF.q]; // turn them into NodeList
	return children.length <= 1 ? $(children[0]) : children;
}

// Query string only when templating

const pipes_handler = {
	get: function (target, prop, receiver) {
		return prop === $.DEF.q
			? target
			: function (...values) {
					const res = $.p[prop].call(target, ...values);
					return $._(res)?.[$.DEF.p];
			  };
	},
};

// CHAINABLE (can return null)
$.p = {
	// PROXY OF THEH MAIN TWO OBJECTS
	$: function (query) {
		if (query instanceof NodeList) {
			return undefined;
		}
		return $(query, this);
	},
	$$: function (query) {
		if (query instanceof NodeList) {
			return undefined;
		}
		return $$(query, this);
	},
	// EVENTS
	on: function (event_name, handler, options) {
		this[$.DEF.f].forEach((n) =>
			n.addEventListener(event_name, handler, options)
		);
		return this;
	},
	off: function (event_name, handler, options) {
		this[$.DEF.f].forEach((n) =>
			n.removeEventListener(event_name, handler, options)
		);
		return this;
	},
	trigger: function (event_name, options) {
		this[$.DEF.f].forEach((n) =>
			n.dispatchEvent(new Event(event_name, options))
		);
		return this;
	},
	// ANIMATIONS
	css: function (obj_css, transition) {
		this[$.DEF.f].forEach((n) => {
			if (transition) {
				n.style.transition = transition;
				Object.assign(n.style, obj_css);
				n[$.DEF.p].on(
					"transitionend",
					function () {
						n.style.transition = "";
					},
					{ once: true }
				);
			} else {
				Object.assign(n.style, obj_css);
			}
		});
		return this;
	},
	transitionEndAll: function (fun) {
		const thisIter = is_iterator(this) ? this : [this];
		const iterElements = thisIter[Symbol.iterator]();
		function iterNext() {
			const iterObj = iterElements.next();
			if (iterObj.done) {
				fun();
			} else {
				$(iterObj.value)[$.DEF.p].on("transitionend", iterNext, {
					once: true,
				});
			}
		}
		iterNext();
		return this;
	},
	stop: function () {
		this[$.DEF.f].forEach((n) => {
			const cur_style = n[$.DEF.f].getComputedStyle();
			Object.assign(n.style, cur_style);
			n.style.transition = "";
		});
		return this;
	},
	// CONVENIENCE METHODS
	addRef: function (link) {
		assert(Object.keys(link).length === 0, "Provide an empty object");
		link.get = this;
		Object.seal(link);
		return this;
	},
	andThen: function (fun) {
		fun(this);
		return this;
	},
	addClass: function (cls) {
		this[$.DEF.f].forEach((n) => n.classList.add(cls));
		return this;
	},
	removeClass: function (cls) {
		this[$.DEF.f].forEach((n) => n.classList.remove(cls));
		return this;
	},
	// FAMILY
	children: function () {
		if (this instanceof NodeList) {
			return undefined;
		}
		return $$(":scope > *", this);
	},
	siblings: function () {
		if (this instanceof NodeList) {
			return undefined;
		}
		const rndCls = "__not_sibling_of_itself";
		this.classList.add(rndCls);
		const siblings = $$(`:scope > :not(.${rndCls})`, this.parentNode);
		this.classList.remove(rndCls);
		return siblings;
	},
	parent: function () {
		if (this instanceof NodeList) {
			return undefined;
		}
		return this.parentNode;
	},
	nth: function (i) {
		if (this instanceof Element) {
			return undefined;
		}
		return this[i];
	},
	// DOM MANIPULATION
	remove: function () {
		this[$.DEF.f].forEach((n) => n.remove());
		return this;
	},
	empty: function () {
		this[$.DEF.f].forEach((n) => n[$.DEF.p].children().remove());
		return this;
	},
	replaceWith: function (elem) {
		$._(elem)[$.DEF.f].spread((...n) => this.replaceWith(...n));
		return this;
	},
	append: function (elem) {
		$._(elem)[$.DEF.f].spread((...n) => this.append(...n));
		return this;
	},
	prepend: function (elem) {
		$._(elem)[$.DEF.f].spread((...n) => this.prepend(...n));
		return this;
	},
	appendTo: function (elem) {
		$._(elem)[$.DEF.p].append(this);
		return this;
	},
	prependTo: function (elem) {
		$._(elem)[$.DEF.p].prepend(this);
		return this;
	},
	after: function (elem) {
		$._(elem)[$.DEF.f].spread((...n) => this.after(...n));
		return this;
	},
	before: function (elem) {
		$._(elem)[$.DEF.f].spread((...n) => this.before(...n));
		return this;
	},
	insertAfter: function (elem) {
		$._(elem)[$.DEF.p].after(this);
		return this;
	},
	insertBefore: function (elem) {
		$._(elem)[$.DEF.p].before(this);
		return this;
	},
};

// FUNCTIONS

const functions_handler = {
	get: function (target, prop, receiver) {
		return $.f[prop].bind(target);
	},
};

$.f = {
	forEach: function (fun) {
		if (this instanceof Element) {
			fun(this);
		} else if (this) {
			this.forEach((e) => fun($(e)));
		}
	},
	spread: function (fun) {
		if (this instanceof Element) {
			return fun(this);
		} else {
			return fun(...this);
		}
	},
	andThen: function (fun) {
		return fun(this);
	},
	getStyle: function () {
		if (this instanceof NodeList) {
			return undefined;
		}
		const style = this.style;
		const css_obj = {};
		for (const name of style) {
			const value = style.getPropertyValue(name);
			if (value !== "") {
				css_obj[name] = value;
			}
		}
		return css_obj;
	},
	getComputedStyle: function () {
		if (this instanceof NodeList) {
			return undefined;
		}
		const computed_style = window.getComputedStyle(this);
		const abs_style = this[$.DEF.f].getStyle();
		return Object.fromEntries(
			Object.keys(abs_style).map((prop) => [prop, computed_style[prop]])
		);
	},
	attr: function (name, value) {
		if (this instanceof NodeList) {
			return undefined;
		}
		if (value === undefined) {
			return this.getAttribute(name);
		} else if (value) {
			this.setAttribute(name, value);
		} else {
			this.removeAttribute(name);
		}
	},
};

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

function assert(condition, message) {
	if (!condition) {
		throw new Error(message);
	}
}

function is_promise(obj) {
	return typeof obj?.then === "function";
}

function is_iterator(obj) {
	return typeof obj?.[Symbol.iterator] === "function";
}

// EXPORT

export { $, $$, $$$ };

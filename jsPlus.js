// STANDARD SELECTORS

function $(query, query_of = document) {
	return _$(query_of.querySelector(query));
}

function $$(query, query_of = document) {
	return _$(query_of.querySelectorAll(query));
}

function _$(elem) {
	if (isValidElement(elem) && elem && !elem.p) {
		Object.defineProperty(elem, "p", {
			value: new Proxy(elem, pipes_handler),
			writeable: false,
			configurable: false,
		});
		Object.defineProperty(elem, "f", {
			value: new Proxy(elem, functions_handler),
			writeable: false,
			configurable: false,
		});
	}
	return elem;
}

// internal utilities

function isValidElement(elem) {
	return (
		elem == null ||
		elem instanceof Node ||
		elem instanceof NodeList ||
		elem instanceof HTMLCollection
	);
}

function assertIsValid(elem) {
	assert(
		isValidElement(elem),
		"Element is neiter nullish, not a Node, nor a NodeList, nor an HTMLCollection"
	);
}

// TEMPLATE CLASS

/**
 * These elements will be replaced by the html elements once they are attached to the DOM.
 * Doing so removes the edge where a promise is being fulfilled and
 * replaces a 0-level html element (held in JS and not attached to the DOM)
 */
class HTMLPromise extends Node {
	constructor() {
		super();
	}
	connectedCallback() {
		const $this = _$(this);
		$this.promise.then((res) => {
			// render iteratively
			res = $$$`${res}`;
			$this.p.replaceWith(res);
			$this.p.remove();
			res.p.trigger("after_promise");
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
 * @param {array[string]} strings
 * @param  {...any} values
 * @returns {Node}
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
	const prop_root = _$(document.createElement("div"));
	prop_root.innerHTML = string_elements.join(""); // append to prop root
	queue.forEach(([id, value]) => {
		prop_root.p.$(`#${id}`).replaceWith(value);
	});
	const children = prop_root.childNodes; // turn them into NodeList
	return _$(children.length <= 1 ? children[0] : children);
}

// Query string only when templating

const pipes_handler = {
	get: function (target, prop, receiver) {
		return prop === "q"
			? target
			: function (...values) {
					const res = $.p[prop].call(target, ...values);
					assertIsValid(res);
					return _$(res)?.p;
			  };
	},
};

// CHAINABLE (can return null)
$.p = {
	// PROXY OF THEH MAIN TWO OBJECTS
	$: function (query) {
		return $(query, this);
	},
	$$: function (query) {
		return $$(query, this);
	},
	// EVENTS
	on: function (event_name, handler, options) {
		this.f.applyAll((n) => n.addEventListener(event_name, handler, options));
		return this;
	},
	off: function (event_name, handler, options) {
		this.f.applyAll((n) => n.removeEventListener(event_name, handler, options));
		return this;
	},
	trigger: function (event_name, options) {
		this.f.applyAll((n) => n.dispatchEvent(new Event(event_name, options)));
		return this;
	},
	// ANIMATIONS
	css: function (obj_css, transition) {
		this.f.applyAll((n) => {
			if (transition != null) {
				n.style.transition = transition;
				Object.assign(n.style, obj_css);
				n.p.on(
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
				_$(iterObj.value).p.on("transitionend", iterNext, {
					once: true,
				});
			}
		}
		iterNext();
		return this;
	},
	stop: function () {
		this.f.applyAll((n) => {
			const cur_style = n.f.getComputedStyle();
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
		this.classList.add(cls);
		return this;
	},
	removeClass: function (cls) {
		this.classList.remove(cls);
		return this;
	},
	// FAMILY
	children: function () {
		return this.childNodes;
	},
	parent: function () {
		return this.parentElement;
	},
	nth: function (i) {
		return this[i];
	},
	// DOM MANIPULATION
	remove: function () {
		this.f.applyAll((n) => n.remove());
		return this;
	},
	empty: function () {
		this.innerHTML = "";
		return this;
	},
	replaceWith: function (elem) {
		_$(elem).f.spread((...n) => this.replaceWith(...n));
		return this;
	},
	append: function (elem) {
		_$(elem).f.spread((...n) => this.append(...n));
		return this;
	},
	prepend: function (elem) {
		_$(elem).f.spread((...n) => this.prepend(...n));
		return this;
	},
	appendTo: function (elem) {
		_$(elem).p.append(this);
		return this;
	},
	prependTo: function (elem) {
		_$(elem).p.prepend(this);
		return this;
	},
	after: function (elem) {
		_$(elem).f.spread((...n) => this.after(...n));
		return this;
	},
	before: function (elem) {
		_$(elem).f.spread((...n) => this.before(...n));
		return this;
	},
	insertAfter: function (elem) {
		_$(elem).p.after(this);
		return this;
	},
	insertBefore: function (elem) {
		_$(elem).p.before(this);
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
	applyAll: function (fun) {
		if (this instanceof Node || this == null) {
			fun(this);
		} else if (this) {
			for (const elem of this) {
				fun(_$(elem));
			}
		}
	},
	spread: function (fun) {
		if (this instanceof Node || this == null) {
			return fun(this);
		} else {
			return fun(...this);
		}
	},
	andThen: function (fun) {
		return fun(this);
	},
	getStyle: function () {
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
		const computed_style = window.getComputedStyle(this);
		const abs_style = this.f.getStyle();
		return Object.fromEntries(
			Object.keys(abs_style).map((prop) => [prop, computed_style[prop]])
		);
	},
	attr: function (name, value) {
		if (value != null) {
			this.setAttribute(name, value);
		} else {
			return this.getAttribute(name);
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

// main
export { $, $$, $$$, _$ };

// utils
export { assert, is_promise, is_iterator, get_random_id };

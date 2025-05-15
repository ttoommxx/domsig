// STANDARD SELECTORS

function $(query, query_of = document) {
	if (query instanceof HTMLElement) {
		return AttachProperies(query);
	} else {
		return AttachProperies(query_of.querySelector(query));
	}
}

function $$(query, query_of = document) {
	return AttachProperies(query_of.querySelectorAll(query));
}

// internal utilities

const proxyHandler = {
	get: function (target, prop, receiver) {
		if (prop === "nf") {
			return target;
		} else if (prop in $.fn.pipes) {
			return function (...values) {
				return $.fn.pipes[prop].call(target, ...values)?.fn;
			};
		} else if (prop in $.fn.functions) {
			return $.fn.functions[prop].bind(target);
		} else {
			throw new Error(
				`${prop} not recognized, add to $.fn.pipes or $.fn.functions`
			);
		}
	},
};

function isValidElement(elem) {
	return elem instanceof HTMLElement || elem instanceof NodeList;
}

function AttachProperies(elem) {
	if (elem && !elem.fn) {
		Object.defineProperty(elem, "fn", {
			value: new Proxy(elem, proxyHandler),
			writeable: false,
			configurable: false,
		});
	}
	return elem;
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
			$this.fn.replaceWith(res);
			$this.fn.remove();
			res.fn.trigger("after_promise");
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
 * @returns {HTMLElement}
 */
function $$$(strings, ...values) {
	// the template can be used as a wrapper to attach properties
	if (isValidElement(strings)) {
		assert(values.length === 0, "Use template properly");
		return AttachProperies(strings);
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
				}
				if (value instanceof HTMLElement) {
					const id = new_id();
					queue.push([id, value]);
					value = `<div id="${id}" style="display: none"></div>`;
				}
				string_elements.push(value);
			});
	}
	string_elements.push(strings[strings.length - 1]);

	// add back the jquery elements via shadow root to make a tree
	const prop_root = AttachProperies(document.createElement("div"));
	prop_root.innerHTML = string_elements.join(""); // append to prop root
	queue.forEach(([id, value]) => {
		prop_root.fn.$(`#${id}`).replaceWith(value);
	});
	const children = prop_root.fn.children().nf;
	return children.length === 1 ? AttachProperies(children[0]) : children;
}

// Query string only when templating

// CHAINABLE (can return null)
const pipes = {
	$: function (query) {
		return $(query, this);
	},
	$$: function (query) {
		return $$(query, this);
	},
	on: function (event_name, handler, options) {
		this.fn.applyAll((n) => n.addEventListener(event_name, handler, options));
		return this;
	},
	off: function (event_name, handler, options) {
		this.fn.applyAll((n) =>
			n.removeEventListener(event_name, handler, options)
		);
		return this;
	},
	trigger: function (event_name, options) {
		this.fn.applyAll((n) => n.dispatchEvent(new Event(event_name, options)));
		return this;
	},
	css: function (obj_css, transition) {
		this.fn.applyAll((n) => {
			if (transition != null) {
				const pre_transition = n.style.transition;
				n.style.transition = transition ?? pre_transition; // if transition is undefined, don't change it
				Object.assign(n.style, obj_css);
				n.fn.on(
					"transitionend",
					function () {
						n.style.transition = pre_transition;
					},
					{ once: true }
				);
			} else {
				Object.assign(n.style, obj_css);
			}
		});
		return this;
	},
	addRef: function (link) {
		assert(Object.keys(link).length === 0, "Provide an empty object");
		link.get = this;
		Object.seal(link);
		return this;
	},
	remove: function () {
		this.fn.applyAll((n) => n.remove());
		return this;
	},
	children: function () {
		return $$(":scope > *", this);
	},
	parent: function () {
		return $$$(this.parentElement);
	},
	replaceWith: function (elem) {
		$$$(elem).fn.spread((x) => this.replaceWith(x));
		return this;
	},
	append: function (elem) {
		$$$(elem).fn.spread((x) => this.append(x));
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
				$$$(iterObj.value).fn.on("transitionend", iterNext, {
					once: true,
				});
			}
		}
		iterNext();
		return this;
	},
};

// FUNCTIONS
const functions = {
	applyAll: function (fun) {
		if (this instanceof HTMLElement) {
			fun(this);
		} else if (this?.forEach) {
			this.forEach((e) => fun($$$(e)));
		} else {
			throw new Error("Not HTML element and does not have forEach");
		}
	},
	spread: function (fun) {
		if (this instanceof HTMLElement) {
			fun(this);
		} else if (is_iterator(this)) {
			fun(...this);
		} else {
			throw new Error("Not HTML and cannot be spread");
		}
	},
	andThen: function (fun) {
		return fun(this);
	},
};

$.fn = {
	pipes: pipes,
	functions: functions,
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
 * @param {function(W): any} put_page put a new page in the browser - argument of serve_page if left undefined
 * @returns {function(W, string): T}
 */
$.router = function (
	serve_page,
	get_page = () => window.location.pathname.slice(1),
	put_page = (page) => page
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
			history.replaceState({}, "", put_page(page));
		} else {
			history.pushState({}, "", put_page(page));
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
	return obj && typeof obj[Symbol.iterator] === "function";
}

// EXPORT

export { $, $$, $$$ };

if (typeof globalThis !== "undefined") {
	globalThis.$ = $;
	globalThis.$$ = $$;
	globalThis.$$$ = $$$;
}

// non global exports

export { assert, is_promise, is_iterator, get_random_id };

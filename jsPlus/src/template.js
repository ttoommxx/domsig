import { is_promise, jsPlusConnect, log } from "./utils.js";
import { Signal } from "./component.js";

////////////////////////////////////////////////// TEMPLATING FUNCTION

/**
 * Custom templating engine. Plain text gets converted to a list of Nodes and falsy objects are skipped.
 * You can pass different object to the template:
 * - Node elements, they will be inserted as is,
 * - css objects via `_$style=${{display: "none"}}`,
 * - events via `_$on=${{click: my_function}}`,
 * - references via `const ref = {}; _$ref=${ref}`,
 * - promises, which will be attached and templated after the element is attached to the DOM `<p>${fetch("some_text").then(r => r.json())}</p>`.
 *
 * @param {Array<string>} strings
 * @param  {...any} values
 * @returns {Node}
 */
function _$(strings, ...values) {
	// initialise templating classes
	const templates = TEMPLATES.concat(_$.templates).map((t) => new t());

	// strings are added as-is
	let string_template = "";
	for (let i = 0; i < values.length; i++) {
		string_template += strings[i];
		// flatten the array if nested and filter out falsy values
		[values[i]]
			.flat(Infinity)
			.forEach((value) => {
				if (value) {
					for (const templ of templates) {
						if (templ.is(value, string_template)) {
							value = templ.read(value, string_template);
							break;
						}
					}
					string_template += value.toString();
				}
			});
	}
	string_template += strings[strings.length - 1];

	const prop_root = document.createElement("template");
	prop_root.innerHTML = string_template.trim();
	const fragment = prop_root.content;

	// attach DOM related objects to the newly created template
	templates.forEach((templ) => templ.write(fragment));

	return fragment;
}

// templating types

/**
 * @param {Promise<any>} promise
 * @returns {Promise<undefined>}
 */
function fun_promise(promise) {
	return async function () {
		try {
			const res = await promise;
			this.replaceWith(res instanceof Node ? res : _$`${res}`);
		} catch (e) {
			log("error", "promise", e);
			this.remove();
		}
	};
}

class _$_proc_node {
	queue = [];
	is(value) {
		return value instanceof Node || is_promise(value);
	}
	read(value) {
		const new_node = is_promise(value)
			? new jsPlusConnect(fun_promise(value))
			: value;
		this.queue.push(new_node);
		return `<template _$node="${this.queue.length - 1}"></template>`;
	}
	write(prop_root) {
		if (this.queue.length) {
			prop_root
				.querySelectorAll("[_\\$node]")
				.forEach((elem) => {
					const n = elem.getAttribute("_$node");
					elem.replaceWith(this.queue[n]);
				});
		}
	}
}

class _$_proc_events {
	queue = [];
	is(value, prev_t) {
		return typeof value === "object" &&
			prev_t.match(/_\$on\s*=\s*$/);
	}
	read(value) {
		this.queue.push(value);
		return `"${this.queue.length - 1}"`;
	}
	write(prop_root) {
		if (this.queue.length) {
			prop_root
				.querySelectorAll("[_\\$on]")
				.forEach((elem) => {
					const n = elem.getAttribute("_$on");
					const events = this.queue[n];
					for (const e_type in events) {
						elem.addEventListener(e_type, events[e_type]);
					}
					elem.removeAttribute("_$on");
				});
		}
	}
}

class _$_proc_style {
	queue = [];
	is(value, prev_t) {
		return typeof value === "object" &&
			prev_t.match(/_\$style\s*=\s*$/);
	}
	read(value) {
		this.queue.push(value);
		return `"${this.queue.length - 1}"`;
	}
	write(prop_root) {
		if (this.queue.length) {
			prop_root
				.querySelectorAll("[_\\$style]")
				.forEach((elem) => {
					const n = elem.getAttribute("_$style");
					const style_obj = this.queue[n];
					if (style_obj instanceof Signal) {
						Signal.new({
							fun: (new_obj) =>
								Object.assign(elem.style, new_obj),
						}, style_obj);
					} else {
						Object.assign(elem.style, style_obj);
					}
					elem.removeAttribute(
						"_$Object.assign(elem.style, style_obj);style",
					);
				});
		}
	}
}

// TODO: possible put style into this, as a special case. class it already good enough though cause you can set it via
// abc.setAttribute("class", "hello world")
// also check if
class _$_proc_attr {
	dict = {};
	is(value, prev_t) {
		return value instanceof Signal &&
			prev_t.match(/_\$\S+\s*=\s*$/);
	}
	read(value, prev_t) {
		// here we save the attribute name and the value
		const attr = prev_t.match(/_\$(\S+)\s*=\s*$/)[1];
		this.dict[attr] ??= [];
		this.dict[attr].push(value);
		return `"${this.dict[attr].length - 1}"`;
	}
	write(prop_root) {
		for (const attr in this.dict) {
			prop_root
				.querySelectorAll(`[_\\$${attr}]`)
				.forEach((elem) => {
					const n = elem.getAttribute(`_$${attr}`);
					const signal = this.dict[attr][n];
					Signal.new({
						fun: (new_value) => elem.setAttribute(attr, new_value),
						init: new_value,
					}, signal);
					elem.removeAttribute(`_$${attr}`);
				});
		}
	}
}

class _$_proc_ref {
	queue = [];
	is(value, prev_t) {
		return typeof value === "object" &&
			prev_t.match(/_\$ref\s*=\s*$/);
	}
	read(value) {
		this.queue.push(value);
		return `"${this.queue.length - 1}"`;
	}
	write(prop_root) {
		if (this.queue.length) {
			prop_root
				.querySelectorAll("[_\\$ref]")
				.forEach((elem) => {
					const n = elem.getAttribute("_$ref");
					const ref_obj = this.queue[n];
					ref_obj.get = elem;
					elem.removeAttribute("_$ref");
				});
		}
	}
}

const TEMPLATES = [
	_$_proc_node,
	_$_proc_events,
	_$_proc_style,
	_$_proc_attr,
	_$_proc_ref,
];

_$.templates = [];

export { _$ };

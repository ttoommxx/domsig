import { isPromise, log, noop } from "./utils.js";
import { Signal } from "./signal.js";

////////////////////////////////////////////////// CONNECT CALLBACK ELEMENT

class jsPlusConnect extends HTMLElement {
  #onconnect;

  /**
   * @param {function(): void} onconnect function to run after connecting, jsPlusConnect will will be passed as "this" context
   */
  constructor(onconnect) {
    super();
    this.style.setProperty("display", "none", "important");
    this.setAttribute("role", "none");

    this.#onconnect = function () {
      this.#onconnect = noop;
      onconnect.call(this);
    };
  }

  connectedCallback() {
    this.#onconnect();
  }
}
customElements.define("jsplus-connect", jsPlusConnect);

////////////////////////////////////////////////// TEMPLATING FUNCTION

// ATTRIBUTES:
// _$node
// _$ref
// _$on
// _$style
// _$a-\S+
// _$signal

/**
 * Custom templating engine. Plain text gets converted to a list of Nodes and falsy objects are skipped.
 * You can pass different object to the template:
 * - Node elements, they will be inserted as is,
 * - css objects via `_$style=${{display: "none"}}` or signals returning an object,
 * - custom attributes via `_$a-{ATTR}` or signals return strings,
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
  const templates = TEMPLATES.map((t) => new t());

  // strings are added as-is
  let string_template = "";
  for (let i = 0; i < values.length; i++) {
    string_template += strings[i];
    // flatten the array if nested and filter out falsy values
    [values[i]].flat(Infinity).forEach((value) => {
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

class _$NodePromise {
  queue = [];
  is(value) {
    return value instanceof Node || isPromise(value);
  }
  read(value) {
    const new_node = isPromise(value)
      ? new jsPlusConnect(_$NodePromise.funPromise(value))
      : value;
    this.queue.push(new_node);
    return `<template _$node="${this.queue.length - 1}"></template>`;
  }
  write(prop_root) {
    if (this.queue.length) {
      prop_root.querySelectorAll("[_\\$node]").forEach((elem) => {
        const n = elem.getAttribute("_$node");
        elem.replaceWith(this.queue[n]);
      });
    }
  }

  /**
   * @param {Promise<any>} promise
   * @returns {Promise<undefined>}
   */
  static funPromise(promise) {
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
}

class _$Ref {
  queue = [];
  is(value, prev_t) {
    return typeof value === "object" && prev_t.match(/_\$ref\s*=\s*$/);
  }
  read(value) {
    this.queue.push(value);
    return `"${this.queue.length - 1}"`;
  }
  write(prop_root) {
    if (this.queue.length) {
      prop_root.querySelectorAll("[_\\$ref]").forEach((elem) => {
        const n = elem.getAttribute("_$ref");
        const ref_obj = this.queue[n];
        ref_obj.get = elem;
        elem.removeAttribute("_$ref");
      });
    }
  }
}

class _$Events {
  queue = [];
  is(value, prev_t) {
    return typeof value === "object" && prev_t.match(/_\$on\s*=\s*$/);
  }
  read(value) {
    this.queue.push(value);
    return `"${this.queue.length - 1}"`;
  }
  write(prop_root) {
    if (this.queue.length) {
      prop_root.querySelectorAll("[_\\$on]").forEach((elem) => {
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

class _$Style {
  queue = [];
  is(value, prev_t) {
    return typeof value === "object" && prev_t.match(/_\$style\s*=\s*$/);
  }
  read(value) {
    this.queue.push(value);
    return `"${this.queue.length - 1}"`;
  }
  write(prop_root) {
    if (this.queue.length) {
      prop_root.querySelectorAll(`[_\\$style]`).forEach((elem) => {
        const n = elem.getAttribute("_$style");
        const style_obj = this.queue[n];
        if (style_obj instanceof Signal) {
          Signal.new(
            {
              fun: (new_value) => Object.assign(elem.style, new_value),
            },
            style_obj,
          );
        } else {
          Object.assign(elem.style, style_obj);
        }
        elem.removeAttribute(`_$style`);
      });
    }
  }
}

class _$Attribute {
  dict = {};
  is(_value, prev_t) {
    // value can be anything really
    return prev_t.match(/_\$a-\S+\s*=\s*$/);
  }
  read(value, prev_t) {
    // here we save the attribute name and the value
    const attr = prev_t.match(/_\$a-(\S+)\s*=\s*$/)[1];
    this.dict[attr] ??= [];
    this.dict[attr].push(value);
    return `"${this.dict[attr].length - 1}"`;
  }
  write(prop_root) {
    for (const attr in this.dict) {
      prop_root.querySelectorAll(`[_\\$a-${attr}]`).forEach((elem) => {
        const n = elem.getAttribute(`_$a-${attr}`);
        const attr_obj = this.dict[attr][n];
        if (attr_obj instanceof Signal) {
          Signal.new(
            {
              fun: (new_value) => elem.setAttribute(attr, new_value),
            },
            attr_obj,
          );
        } else {
          elem.setAttribute(attr, attr_obj);
        }
        elem.removeAttribute(`_$a-${attr}`);
      });
    }
  }
}

class _$Signal {
  queue = [];
  is(value) {
    return value instanceof Signal;
  }
  read(value) {
    this.queue.push({
      start: document.createComment("["),
      end: document.createComment("]"),
      value,
    });
    return `<template _$signal="${this.queue.length - 1}"></template>`;
  }
  write(prop_root) {
    if (this.queue.length) {
      prop_root.querySelectorAll("[_\\$signal]").forEach((elem) => {
        const n = elem.getAttribute("_$signal");
        const { start, end, value } = this.queue[n];
        elem.replaceWith(start, end);
        Signal.new(
          {
            fun: (new_val) => {
              while (start.nextSibling !== end) {
                start.nextSibling.remove();
              }
              if (new_val != null) {
                start.after(_$`${new_val}`);
              }
            },
          },
          value,
        );
      });
    }
  }
}

const TEMPLATES = [
  _$NodePromise,
  _$Events,
  _$Ref,
  _$Style,
  _$Attribute,
  _$Signal,
];

export { _$ };

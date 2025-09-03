////////////////////////////////////////////////// DEBUGGING TOOLS

const METADATA = new WeakMap();
let _IS_DEBUG_OPEN = false;
let _DEBUG_COUNT = 0;
/**
 * Main function used to communicate to the extension
 *
 * @param {Node} node node the event originates from
 * @param {string} action action to pass, the supported ones are: add, delete, update
 * @param {Object} extra extra dictionary to unwrap
 */
function DEBUG_send(node, action, extra) {
    if (_IS_DEBUG_OPEN) {
        const metadata = METADATA.get(node);
        // if first time setting it up, add id and number of renders
        if (!("id" in metadata)) {
            metadata.id = _DEBUG_COUNT++;
            metadata.num_renders = 0;
        } else {
            metadata.num_renders++;
        }
        Object.assign(metadata, extra);

        const origin_node = action === "remove" ? document : node;
        origin_node.dispatchEvent(
            new CustomEvent("_$_dom_info", {
                detail: { action, ...metadata },
                bubbles: true,
                composed: true, // so that it can cross shadown dom and get to document
            }),
        );
    }
}

// when receiving a request from the extension, send over every node present
document.addEventListener("_$_handshake", function ({ detail: { action } }) {
    if (action === "exists") {
        _log("log", "debug", "Handshake from extension received");
        // setup the document and send signal to the content.js
        _IS_DEBUG_OPEN = true;
        METADATA.set(document, { node_type: "setup" });
        DEBUG_send(document, "add");
        _IS_DEBUG_OPEN = false;
    } else if (action === "open" && !_IS_DEBUG_OPEN) {
        _log("debug", "debug", "Opening debug");
        // send a snapshot of the current DOM if the debugging is still closed
        _IS_DEBUG_OPEN = true;
        const node_iterator = document.createNodeIterator(document);
        let node = node_iterator.nextNode(); // skip document
        while ((node = node_iterator.nextNode())) {
            if (METADATA.has(node)) {
                DEBUG_send(node, "add");
            }
        }
        // keep the debug open!
    }
});

////////////////////////////////////////////////// TEMPLATING FUNCTION

class jsPlusPromise extends HTMLElement {
    #onconnect;

    constructor(promise) {
        super();
        this.style.setProperty("display", "none", "important");
        this.setAttribute("role", "none");

        METADATA.set(this, { node_type: "promise" });
        this.#onconnect = async function () {
            this.#onconnect = noop;
            try {
                const res = await promise;
                this.replaceWith(res instanceof Node ? res : _$`${res}`);
            } catch (e) {
                _log("error", "promise", e);
                this.remove();
            }
        };
    }

    connectedCallback() {
        DEBUG_send(this, "add");
        this.#onconnect();
    }

    disconnectedCallback() {
        DEBUG_send(this, "remove");
    }
}
customElements.define("jsplus-promise", jsPlusPromise);

/**
 * Custom templating engine. Plain text gets converted to a list of Nodes and falsy objects are skipped.
 * You can pass different object to the template:
 * - Node elements, they will be inserted as is,
 * - css objects via `_$css=${{display: "none"}}`,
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

class _$_proc_node {
    queue = [];
    is(value) {
        return value instanceof Node || is_promise(value);
    }
    read(value) {
        const new_node = is_promise(value) ? new jsPlusPromise(value) : value;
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
            typeof prev_t === "string" &&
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

class _$_proc_css {
    queue = [];
    is(value, prev_t) {
        return typeof value === "object" &&
            typeof prev_t === "string" &&
            prev_t.match(/_\$css\s*=\s*$/);
    }
    read(value) {
        this.queue.push(value);
        return `"${this.queue.length - 1}"`;
    }
    write(prop_root) {
        if (this.queue.length) {
            prop_root
                .querySelectorAll("[_\\$css]")
                .forEach((elem) => {
                    const n = elem.getAttribute("_$css");
                    const style_obj = this.queue[n];
                    Object.assign(elem.style, style_obj);
                    elem.removeAttribute("_$css");
                });
        }
    }
}

class _$_proc_ref {
    queue = [];
    is(value, prev_t) {
        return typeof value === "object" &&
            typeof prev_t === "string" &&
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
    _$_proc_css,
    _$_proc_ref,
];

_$.templates = [];

////////////////////////////////////////////////// COMPONENT

/**
 * This function is a decorator that allows creating stateful components in vanilla js.
 * Use "this" to access the state and its methods:
 * - `_$$_render`: render the new state;
 * - `_$$_find_shared`: find a shared property in a parent element, for example a symbol;
 * - `_$$_post_render`: run with a callback that will be executed after the rendering phase;
 * - `_$$_render_step`: return the current rendering phase;
 * - `_$$_stale`: stale object, can attach any property and access at any time;
 * - `_$$_react`: reactive wrapper around `_$$_stale`, modify and if after batching modification the stale state has changed, trigger a re-render;
 * -` _$$_shared`: state visible from other components (via `_$$_find_shared`);
 * - `_$$_shared._$$_on_fail`: error boundary, attach it a function to run when a subcomponent fails, and if it returns an element, use that in place of the current component;
 * - `_$$_component`: actual component element;
 *
 * @example
 * 	const Counter = _$$(function () {
 * 		const react = this._$$_react;
 *
 * 		react.count ??= 0;
 * 		this._$$_post_render = () => alert("updated!");

* 		return _$`
 * 		<p _$on=${{click: () => react.count++}}>
 * 			Click to increment
 * 		</p>
 * 		<p>${"" + react.count}</p>
 * 		`;
 * 	});
 *
 * @example
 * 	const DisplayCount = _$$(function(ref) {
 * 		const react = this._$$_react;

* 		ref.react ??= react;
 * 		react.count ??= 1;
 *
 * 		if (react.count === 10) {
 * 			throw new Error("number too high");
 * 		}
 * 		return _$`<p>${this.count}</p>`;
 * 	})
 *
 * 	function Counter() {
 * 		this._$$_shared._$$_on_fail ??= () => _$`<p>FAILURE</p>`;
 * 		const ref = {};
 *
 * 		return _$`
 * 		<p _$on=${{click: () => ref.count++}}>
 * 			Click to increment
 * 		</p>
 * 		${DisplayCount(ref)}
 * 		`;
 * 	}
 *
 * @param {function(...any)} fun any function (even async).
 * Promises according to _$.promise will be awaited, and non-nullish elements inserted.
 * @returns {function(...any)} the function decorated to enable states.
 * Call with context _$$.state() to define a state from parent.
 */
function _$$(fun) {
    if (typeof fun !== "function") {
        throw new Error("_$$ needs to decorate a function");
    }

    return function (...args) {
        return new jsPlusComponent(fun, args);
    };
}

class jsPlusComponent extends HTMLElement {
    #onconnect;
    #ondisconnect;

    // render
    #fun;
    #state;

    // render internals
    #cleanups = [];
    #post_renders = [];
    #render_step = "free";
    #render_flow = Promise.resolve();

    constructor(fun, args) {
        super();
        this.style.setProperty("display", "contents", "important");
        this.setAttribute("role", "none");

        METADATA.set(this, { node_type: "component", name: fun.name });

        // STATES
        const { stale, react } = this.#get_states();
        const shared = {};
        SHARED.set(this, shared);

        this.#state = Object.freeze(Object.setPrototypeOf({
            _$$_render: () => this.#_$$_render(),
            _$$_find_shared: (key) => this.#_$$_find_shared(key),
            _$$_post_render: (fun) => this.#_$$_post_render(fun),
            _$$_render_step: () => this.#render_step,
            _$$_stale: stale,
            _$$_react: react,
            _$$_shared: shared,
            _$$_component: this,
        }, _$$.prototype));
        // state is frozen and is an instance of _$$

        this.#fun = fun.bind(this.#state, ...args);

        this.#onconnect = function () {
            this.#onconnect = noop;
            this.#_$$_render();
        };
    }

    connectedCallback() {
        DEBUG_send(this, "add");
        this.#onconnect();
    }

    disconnectedCallback() {
        DEBUG_send(this, "remove");
        this.#run_cleanup();
    }

    /////////////////////////////////// RENDERING CYCLE

    #add_flow(...funs) {
        if (this.#render_step === "failed") {
            throw new Error("Interacting with jsPlus after a failure");
        }
        funs.forEach((fun) => {
            this.#render_flow = this.#render_flow.then(fun);
        });
        // always attach fallback
        this.#render_flow = this.#render_flow.catch((e) => this.#fallback(e));
    }

    #run_cleanup() {
        this.#render_step = "cleanup";

        const cleanup = this.#cleanups.reverse().map(async_wrap);
        this.#post_renders = [];
        this.#cleanups = [];

        return Promise.all(cleanup);
    }

    async #render() {
        // RENDER PHASE
        this.#render_step = "render";

        let exec_time = performance.now();
        let new_render = this.#fun();
        if (is_promise(new_render)) {
            new_render = await new_render;
        }
        exec_time = performance.now() - exec_time;
        if (new_render != null) {
            this.replaceChildren(new_render);
        } else {
            this.replaceChildren();
        }
        DEBUG_send(this, "update", { exec_time });

        // POST RENDER PHASE
        this.#render_step = "post render";

        // if they are sync they run synchronously, one after the other, then they are awaited - no fail here
        const pr = await Promise.allSettled(this.#post_renders.map(async_wrap));
        let err;
        pr.forEach(({ status, reason, value }) => {
            if (status === "rejected") {
                err = reason;
            } else if (typeof value === "function") {
                this.#cleanups.push(value.bind(this.#state));
            } else if (value != null) {
                _log("warn", "post-render", `"${value}" is not a function`);
            }
        });
        return err ? Promise.reject(err) : Promise.resolve();
    }

    /**
     * Find a parent of component having a fallback and run and replace the component with it.
     *
     * If no such parent is found, remove the component itself.
     *
     * Returns a rejected promise so to block the flow.
     *
     * @param {Error} err
     * @returns {Promise<Error>}
     */
    async #fallback(err) {
        _log("error", this.#render_step, err);
        this.#render_step = "failed";

        let boundary = find_shared_node(this, "_$$_on_fail");
        let fallback;
        if (boundary) {
            try {
                const on_fail = SHARED.get(boundary)._$$_on_fail;
                fallback = on_fail.call(this.#state, err);
                if (is_promise(fallback)) {
                    fallback = await fallback;
                }
            } catch (e) {
                _log("error", "error-fallback", e);
                fallback = null;
            }
        } else {
            _log("warn", "error-fallback", "error boundary not found");
            boundary = this;
        }
        // replacing with fallback if it exists
        _log("debug", "error-fallback", "unmounting component", boundary);
        if (fallback != null) {
            boundary.replaceWith(fallback);
        } else {
            boundary.remove();
        }
        return Promise.reject(err);
    }

    /**
     * Schedule render of the component. The function is asynchronous to await on async components and do state batching.
     * The batching is done via microqueue. If the render fails, a fallback component is used instead.
     */
    #_$$_render() {
        this.#add_flow(
            () => this.#run_cleanup(),
            () => this.#render(),
            () => this.#render_step = "free", // if all is well
        );
    }

    /**
     * Register a function to post render actions
     *
     * @param {function()} fun
     */
    #_$$_post_render(fun) {
        if (this.#render_step !== "render") {
            throw new Error("Can register post render only during rendering");
        }
        if (typeof fun !== "function") {
            throw new Error("Post render needs to be a function");
        }
        this.#post_renders.push(fun.bind(this.#state));
    }

    /////////////////////////////////// STATES

    /**
     * Reactive states are proxies over stale that schedule re-renders when the state is going to change.
     *
     * @returns {{stale: Object, react: ProxyConstructor}} the proxy reactive state
     */
    #get_states() {
        const stale = {};
        let tmp_obj = {};
        let scheduled = false;

        const resolve_and_render = () => {
            this.#render_step = "state resolution";

            // resolve
            let changed = false;
            for (const key in tmp_obj) {
                const value = tmp_obj[key];
                if (key in stale && !Object.is(value, stale[key])) {
                    changed = true;
                }
                stale[key] = value;
            }

            // clear and re-render
            tmp_obj = {};
            scheduled = false;
            if (changed) {
                this.#_$$_render();
            }
        };

        return {
            stale,
            react: new Proxy(stale, {
                set: (stale, key, value) => {
                    tmp_obj[key] = value;
                    if (!scheduled) {
                        scheduled = true;
                        this.#add_flow(resolve_and_render);
                    }
                    return true;
                },
                get: (stale, key) => {
                    return key in tmp_obj ? tmp_obj[key] : stale[key];
                },
                deleteProperty: (stale, key) => {
                    delete tmp_obj[key];
                    return true;
                },
            }),
        };
    }

    /**
     * Given an identifier, such as a string or a symbol, find the closest parent whose state has such symbol.
     * This can be used to communicate with other objects outside of jsPlus.
     *
     * @param {Symbol | string} key property key, such as symbol or string
     * @returns {any} the property of the state if found otherwise undefined
     */
    #_$$_find_shared(key) {
        const node = find_shared_node(this.parentNode, key);
        return SHARED.get(node)[key];
    }
}
customElements.define("jsplus-component", jsPlusComponent);

// SHARED STATES

const SHARED = new WeakMap();
/**
 * Find a node having a shared state with a certain key.
 *
 * @param {Node} node
 * @param {string | Symbol} key string or symbol to search as a owned property in the shared states
 * @returns {Node | undefined} node whose shared state has the key, otherwise undefined
 */
function find_shared_node(node, key) {
    while (node) {
        if (node instanceof jsPlusComponent && key in SHARED.get(node)) {
            return node;
        }
        node = node.parentNode;
    }
}

////////////////////////////////////////////////// ROUTER

/**
 * Use the router as a decorator to your page opener. It will manage the browser history automatically.
 * Moreover, you can pass a new parameter to your page opener called call_type and override the history by setting it to "replace"
 * When call_type === "restore" (restore the page, say after a reload), the router would run get_page() (or read from the url).
 * In this case, page will be used if get_page is falsy.
 *
 * @template W
 * @param {Object} props
 * @param {function(W)} props.serve_page function that opens the pages
 * @param {function(Object | string): W} props.get_page pass popstate event or "restore" and get the current page - read the url pathname if left undefined
 * @param {function(W): [Object, string | URL | null]} props.put_page put a new page in the browser - argument of serve_page if left undefined
 * @returns {function(W, string)}
 */
function router({
    serve_page,
    get_page = () => globalThis.location.pathname,
    put_page = (page) => [{}, page],
}) {
    _log("debug", "router", "Using jsPlus router");

    globalThis.addEventListener("popstate", (event) => {
        serve_page(get_page(event));
    });

    return (page, call_type) => {
        setTimeout(() => {
            if (call_type === "restore") {
                page = get_page("restore") || page;
            }
            const [page_state, url] = put_page(page);
            if (call_type === "replace") {
                history.replaceState(page_state, "", url);
            } else {
                history.pushState(page_state, "", url);
            }
            serve_page(page);
        });
    };
}

////////////////////////////////////////////////// MISC

async function async_wrap(f, ...args) {
    return f(...args);
}

function is_promise(obj) {
    return typeof obj?.then === "function";
}

function _log(type, source, ...messages) {
    console[type](`jsPlus ${source}:`, ...messages);
}

function noop() { }

const INFO = {
    VERSION: 8,
    START_TIME: new Date(),
    FUNCTIONS: ["_$", "_$$", "router"],
    PROPERTIES: ["_$$.state", "_$.templates"],
};

// EXPORT

export { _$, _$$, INFO, router };

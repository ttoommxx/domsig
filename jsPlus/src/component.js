import {
	ident,
	is_promise,
	log,
	PROMISE_PENDING,
	promise_wrap,
} from "./utils.js";

////////////////////////////////////////////////// DEBUGGING TOOLS

const METADATA = new WeakMap();
let _IS_DEBUG_OPEN = false;
let _DEBUG_COUNT = 0;
/**
 * Main function used to communicate to the extension
 *
 * @param {Node} node node the event originates from
 * @param {string} action action to pass, the supported ones are: add, delete, update
 */
function DEBUG_send(node, action, exec_time) {
	METADATA.get(node).exec_time = exec_time;

	if (_IS_DEBUG_OPEN) {
		const origin_node = action === "remove" ? document : node;
		origin_node.dispatchEvent(
			new CustomEvent("_$_dom_info", {
				detail: { action, ...METADATA.get(node) },
				bubbles: true,
				composed: true, // so that it can cross shadown dom and get to document
			}),
		);
	}
}

// when receiving a request from the extension, send over every node present
document.addEventListener("_$_handshake", function ({ detail: { action } }) {
	if (action === "exists") {
		log("log", "debug", "Handshake from extension received");
		// setup the document and send signal to the content.js
		_IS_DEBUG_OPEN = true;
		METADATA.set(document, { type: "setup" });
		DEBUG_send(document, "add");
		_IS_DEBUG_OPEN = false;
	} else if (action === "open" && !_IS_DEBUG_OPEN) {
		log("debug", "debug", "Opening debug");
		_IS_DEBUG_OPEN = true;
		// send a snapshot of the current DOM if the debugging is still closed
		const iter = document.createNodeIterator(document);
		let node;
		while ((node = iter.nextNode())) { // skip document
			if (METADATA.has(node)) {
				DEBUG_send(node, "add");
			}
		}
		// keep the debug open!
	}
});

////////////////////////////////////////////////// COMPONENT

/**
 * This function is a decorator that allows creating stateful components in vanilla js.
 * Use "this" to access the state and its methods:
 * - `component`: top level custom html element
 * - `find_shared`: find a shared property in a parent element, for example a symbol;
 * - `post_render`: run with a callback that will be executed after the rendering phase;
 * - `render_step`: return the current rendering phase;
 * -` shared`: state visible from other components (via `find_shared`);
 * - `shared._$$_on_fail`: error boundary, attach it a function to run when a subcomponent fails, and if it returns an element, use that in place of the current component;
 * - `signal`: create a signal and run it immediately
 *
 * @example
 * 	function Counter() {
 * 		this.shared._$$_on_fail = () => _$`<p>FAILURE</p>`;
 *
 * 		const count = this.signal({
 * 			fun: (c) => {
 * 				if (c === 10) throw new Error("very big number");
 * 				return c+1;
 * 			},
 * 			init: 0
 * 		});
 *
 * 		return _$`
 * 			<p _$on=${{click: () => count.set()}}>
 * 				Click to increment
 * 			</p>
 * 			<p>${count}</p>
 * 		`;
 * 	}
 *
 * @param {function(this: StateAPI, ...any): any} fun any function (even async).
 * Promises according to _$.promise will be awaited, and non-nullish elements inserted.
 * @returns {function(...any): any} the function decorated to enable states.
 * Call with context _$$.state() to define a state from parent.
 */
function _$$(fun) {
	if (typeof fun !== "function") {
		throw new Error("_$$ needs to decorate a function");
	}

	return function (...args) {
		const name = `jsplus-${fun.name.toLowerCase()}`;
		if (!customElements.get(name)) {
			class jsPlusComponentSub extends jsPlusComponent {
				constructor(...args) {
					super(...args);
				}
			}
			customElements.define(name, jsPlusComponentSub);
		}
		return new (customElements.get(name))(fun, args);
	};
}

class jsPlusComponent extends HTMLElement {
	#shared = {};

	// render
	#args;
	#fun;

	// render internals
	#cleanups = [];
	#post_renders = [];
	#render_step = "free";
	#queue_task = new Set();

	/**
	 * @param {function(...any): any} fun original function
	 * @param {...any} args arguments
	 */
	constructor(fun, args) {
		super();
		this.style.setProperty("display", "contents", "important");

		// GLOBAL ATTRIBUTES
		METADATA.set(this, {
			name: fun.name,
			id: _DEBUG_COUNT++,
			type: "component",
		});

		// create trivial arguments when they are not signals
		this.#args = args.map((arg) =>
			arg instanceof Signal ? arg : new Signal({ init: arg })
		);
		const state = new StateAPI({
			component: this,
			render_step: () => this.#render_step,
			reg_post_render: (...args) => this.#reg_post_render(...args),
			reg_signal: (...args) => this.#reg_signal(...args),
			shared: this.#shared,
			find_shared: (...args) => this.#find_shared(...args),
		});
		this.#fun = () => fun.call(state, ...this.#args.map((s) => s.get));
	}

	connectedCallback() {
		DEBUG_send(this, "add");
		this.#add_task(() => this.#render());
	}

	disconnectedCallback() {
		DEBUG_send(this, "remove");
		this.#add_task(() => this.#run_cleanups());
	}

	/////////////////////////////////// RENDERING CYCLE

	/**
	 * Add tasks to the queue_task. Tasks get executed synchronously.
	 *
	 * **WARNING: be careful to await on this, you might get async-soft-locked**
	 *
	 * @param {...function()} funs
	 */
	async #add_task(...funs) {
		if (funs.some((fun) => typeof fun !== "function")) {
			throw new Error("Tasks need to be functions");
		}
		// every time we add a task, we immediately run it
		const running = this.#queue_task.size > 0;
		funs.forEach((fun) => this.#queue_task.add(fun));

		// if it's already running, stop
		if (running) return;

		while (this.#queue_task.size) {
			const [task] = this.#queue_task.values();
			try {
				const r = task();
				if (is_promise(r)) await r;
			} catch (e) {
				return this.#fallback(e);
			}
			this.#queue_task.delete(task);
		}
	}

	async #run_cleanups() {
		this.#render_step = "cleanup";

		const cleanup = this.#cleanups.reverse();
		this.#post_renders = [];
		this.#cleanups = [];
		this.#shared = {}; // reset shared states

		try {
			await Promise.all(cleanup.map(promise_wrap));
		} catch (e) {
			log("error", "cleanup", e);
		}
		return PROMISE_PENDING;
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
		}
		DEBUG_send(this, "update", exec_time);

		// POST RENDER PHASE
		this.#render_step = "post render";

		// if they are sync they run synchronously, one after the other, then they are awaited - no fail here
		const pr = await Promise.allSettled(
			this.#post_renders.map(promise_wrap),
		);
		let err;
		pr.forEach(({ status, reason, value }) => {
			if (status === "rejected") {
				err = reason;
			} else if (typeof value === "function") {
				this.#cleanups.push(value.bind(this));
			} else if (value != null) {
				log("warn", "post-render", `"${value}" is not a function`);
			}
		});
		if (err) {
			return Promise.reject(err);
		} else {
			this.#render_step = "free";
			return Promise.resolve();
		}
	}

	/**
	 * Find a parent of component having a fallback and run and replace the component with it.
	 *
	 * If no such parent is found, remove the component itself.
	 *
	 * Returns a rejected promise so to block the flow.
	 *
	 * @param {Error} err
	 * @returns {Promise}
	 */
	async #fallback(err) {
		log("error", this.#render_step, err);
		this.#render_step = "failed";

		let boundary = this.#find_shared_node(this, "_$$_on_fail");
		let fallback;
		if (boundary) {
			try {
				const on_fail = boundary.#shared._$$_on_fail;
				fallback = on_fail.call(this, err);
				if (is_promise(fallback)) {
					fallback = await fallback;
				}
			} catch (e) {
				log("error", "error-fallback", e);
				fallback = null;
			}
		} else {
			log("warn", "error-fallback", "error boundary not found");
			boundary = this;
		}
		// replacing with fallback if it exists
		log("debug", "error-fallback", "unmounting component");
		if (fallback != null) {
			boundary.replaceWith(fallback);
		} else {
			boundary.remove();
		}

		// chain cleanups automatically in the fallback
		return this.#run_cleanups();
	}

	#reg_post_render(fun) {
		if (this.#render_step !== "render") {
			throw new Error("Can register post render only during rendering");
		}
		if (typeof fun !== "function") {
			throw new Error("Post render needs to be a function");
		}
		this.#post_renders.push(fun.bind(this));
	}

	#reg_signal({ fun, init, equal, wait }, ...signals) {
		signals = signals.map((s) => typeof s === "number" ? this.#args[s] : s);

		const { signal, exec } = Signal.new(
			{ fun, init, equal, add_dag: (p) => this.#add_task(p) },
			...signals,
		);
		this.#cleanups.push(() => signal.del());
		return wait ? exec.then(() => signal) : signal;
	}

	#find_shared(key) {
		const node = this.#find_shared_node(this.parentNode, key);
		return node ? node.#shared[key] : undefined;
	}

	/**
	 * Find a node having a shared state with a certain key.
	 *
	 * @param {Node} node
	 * @param {string | Symbol} key string or symbol to search as a owned property in the shared states
	 * @returns {Node | undefined} node whose shared state has the key, otherwise undefined
	 */
	#find_shared_node(node, key) {
		while (
			node &&
			!(
				node instanceof jsPlusComponent &&
				node.#shared &&
				Object.hasOwn(node.#shared, key)
			)
		) {
			node = node.parentNode;
		}
		return node;
	}
}
customElements.define("jsplus-", jsPlusComponent);

////////////////////////////////////////////////// STATE API

class StateAPI {
	#component;
	#render_step;
	#reg_post_render;
	#reg_signal;
	#shared;
	#find_shared;

	constructor(props) {
		this.#component = props.component;
		this.#render_step = props.render_step;
		this.#reg_post_render = props.reg_post_render;
		this.#reg_signal = props.reg_signal;
		this.#shared = props.shared;
		this.#find_shared = props.find_shared;

		Object.freeze(this);
	}

	/**
	 * @returns {jsPlusComponent} current element holding the component
	 */
	get component() {
		return this.#component;
	}

	/**
	 * @returns {string} rendering step
	 */
	get render_step() {
		return this.#render_step();
	}

	/**
	 * @returns {object} shared object - can be reached by children component
	 */
	get shared() {
		return this.#shared;
	}

	/**
	 * Given an identifier, such as a string or a symbol, find the closest parent whose state has such symbol.
	 * This can be used to communicate with other objects outside of jsPlus.
	 *
	 * @param {Symbol | string} key property key, such as symbol or string
	 * @returns {any} the property of the state if found otherwise undefined
	 */
	find_shared(key) {
		return this.#find_shared(key);
	}

	/**
	 * Register a function to post render actions
	 *
	 * @param {function(): any} fun
	 */
	post_render(fun) {
		return this.#reg_post_render(fun);
	}

	/**
	 * @param {object} props
	 * @param {function(...any): any} props.fun function to run when signal is received or set
	 * @param {any} props.init initial value
	 * @param {function(any, any): boolean} props.equal function used to compare two outputs, defaulted to Object.is
	 * @param {boolean} props.wait set it to return a promise chaining the initial execution
	 * @param {...Signal} signals same amount of signals as the number of arguments of fun
	 * @returns {Signal} signal
	 */
	signal({ fun, init, equal, wait }, ...signals) {
		return this.#reg_signal({ fun, init, equal, wait }, ...signals);
	}
}

Object.setPrototypeOf(StateAPI, _$$.prototype);
Object.freeze(StateAPI.prototype);
Object.freeze(StateAPI);

////////////////////////////////////////////////// SIGNALS

class Signal {
	#add_dag;
	#fun;

	#equal;
	#signals;
	#val;

	#derived = new Set();

	/**
	 * @param {object} props
	 * @param {function(...any): any} props.fun signal function
	 * @param {any} props.init initial value
	 * @param {function(a, b): boolean} props.equal compare function, defaults Object.is
	 * @param {function(function())} props.add_dag function used to add to the flow, defaults to f => f()
	 * @param {boolean} wait set to true to return a promise that resolves into the signal after running
	 * @param {Array} add_to array to add the current signal to
	 * @param {...Signal} signals list of signals fun depends on
	 * @returns {{signal: Signal, exec: Promise<undefined>}} return signal and the promise that fullfils after run
	 */
	static new({ fun, init, equal, add_dag }, ...signals) {
		const signal = new Signal({ fun, init, equal, add_dag }, ...signals);
		const exec = signal.#propagate();
		return { signal, exec };
	}

	constructor(
		{
			fun = ident,
			init,
			equal = (a, b) => Object.is(a, b),
			add_dag = (f) => f(),
		},
		...signals
	) {
		if (typeof fun !== "function") {
			throw new Error("Can only pass a function");
		}
		if (signals.some((s) => !(s instanceof Signal))) {
			throw new Error("Signals can only depend on other signals");
		}
		if (is_promise(init)) {
			throw new Error("Initial value cannot be a promise");
		}
		this.#add_dag = add_dag;
		this.#fun = fun.bind(this);

		this.#val = init;
		this.#equal = equal;
		this.#signals = signals;

		// set derived signals
		signals.forEach((s) => s.#derived.add(this));

		Object.freeze(this);
	}

	/**
	 * @returns {any} the current value
	 */
	get get() {
		return this.#val;
	}

	/**
	 * @returns {number} number of dependent signals
	 */
	get len() {
		return this.#signals.length;
	}

	/**
	 * Reset the signal and remove it from its upstream dependencies.
	 */
	del() {
		// remove reference from parents
		this.#signals.forEach((s) => s.#derived.delete(this));
		// remove signals children
		this.#derived.forEach((s) => s.del());
	}

	/**
	 * Triggers a re-run of the signals and downstream dependent signals. Can reset the initial value when the signal is a root signal.
	 *
	 * @param {any} init new starting value
	 */
	set(init) {
		if (init !== undefined && this.len) {
			throw new Error("Dependent signals can only be re-evaluated");
		}
		if (is_promise(init)) {
			throw new Error("Initial value cannot be a promise");
		}
		this.#add_dag(() => this.#propagate(init));
	}

	/**
	 * Main execution function, it propagates the signal starting from "this".
	 * During the execution, derived signals' arguments are other signals whereas for the first signal, if it's root we can pass an new element as the initial value.
	 */
	async #propagate(init = this.#val) {
		const queue = new Set([this]);
		while (queue.size) {
			// sets respect insertion order, the first element respects BFS
			const [sig] = queue.values();
			queue.delete(sig);

			// if sig is root and sig is this, pass init defaulted to this.#val
			const args = (sig.len === 0 && sig === this) // the first condition is enough actually
				? [init]
				: sig.#signals.map((s) => s.get);
			let new_val = sig.#fun(...args);
			if (is_promise(new_val)) {
				new_val = await new_val;
			}

			// propagate if changed
			const changed = !sig.#equal(new_val, sig.#val);
			sig.#val = new_val;
			if (changed) {
				sig.#derived.forEach((s) => queue.add(s));
			}
		}
	}
}

Object.freeze(Signal.prototype);
Object.freeze(Signal);

export { _$$, Signal };

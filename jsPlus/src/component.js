import { ident, isPromise, log, promiseWrap } from "./utils.js";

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
function _debug_send(node, action, exec_time = -1) {
	if (exec_time >= 0) {
		METADATA.get(node).exec_time = exec_time;
	}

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
		_debug_send(document, "add");
		_IS_DEBUG_OPEN = false;
	} else if (action === "open" && !_IS_DEBUG_OPEN) {
		log("debug", "debug", "Opening debug");
		_IS_DEBUG_OPEN = true;
		// send a snapshot of the current DOM if the debugging is still closed
		const iter = document.createNodeIterator(document);
		let node;
		while ((node = iter.nextNode())) { // skip document
			if (METADATA.has(node)) {
				_debug_send(node, "add");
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
 * - `findShared`: find a shared property in a parent element, for example a symbol;
 * - `postRender`: run with a callback that will be executed after the rendering phase;
 * - `renderStep`: return the current rendering phase;
 * -` shared`: state visible from other components (via `findShared`);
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
			class jsPlusCompSub extends jsPlusComp {
				constructor(...args) {
					super(...args);
				}
			}
			customElements.define(name, jsPlusCompSub);
		}
		return new (customElements.get(name))(fun, args);
	};
}

class jsPlusComp extends HTMLElement {
	#shared = {};

	// render
	#args;
	#fun;

	// render internals
	#cleanups = [];
	#post_renders = [];
	#renderStep = "free";
	#queue_task = [];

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
			renderStep: () => this.#renderStep,
			addPostRender: (...args) => this.#addPostRender(...args),
			addSignal: (...args) => this.#addSignal(...args),
			shared: this.#shared,
			findShared: (...args) => this.#findShared(...args),
		});
		this.#fun = () => fun.call(state, ...this.#args.map((s) => s.get));
	}

	connectedCallback() {
		_debug_send(this, "add");
		this.#addTask(() => this.#render());
	}

	disconnectedCallback() {
		_debug_send(this, "remove");
		this.#addTask(() => this.#runCleanups());
	}

	/////////////////////////////////// RENDERING CYCLE

	/**
	 * Add tasks to the queue_task. Tasks get executed synchronously.
	 *
	 * **WARNING: be careful to await on this, you might get async-soft-locked**.
	 *
	 * When queue task is set to null, it means that cleanups have already run and the queue is closed.
	 *
	 * @param {...function()} funs
	 */
	async #addTask(...funs) {
		if (this.#renderStep === "finished") {
			throw new Error("Queue task closed, cleanup already run");
		}
		if (funs.some((fun) => typeof fun !== "function")) {
			throw new Error("Tasks need to be functions");
		}
		// every time we add a task, we immediately run it
		const running = this.#queue_task.length > 0;
		this.#queue_task.push(...funs);

		// if it's already running, stop
		if (running) return;

		while (this.#renderStep !== "finished" && this.#queue_task.length) {
			const task = this.#queue_task[0];
			try {
				const r = task.call(this);
				if (isPromise(r)) await r;
			} catch (e) {
				await this.#fallback(e);
				await this.#runCleanups();
			}

			this.#queue_task.shift();
		}
	}

	/**
	 * Clean up and set queue task to null, which indicates the task scheduler to stop.
	 */
	async #runCleanups() {
		this.#renderStep = "cleanup";

		const cleanup = this.#cleanups.reverse();
		this.#post_renders = [];
		this.#cleanups = [];
		this.#shared = {}; // reset shared states

		try {
			await Promise.all(cleanup.map(promiseWrap));
		} catch (e) {
			log("error", "cleanup", e);
		}
		this.#renderStep = "finished";
	}

	async #render() {
		// RENDER PHASE
		this.#renderStep = "render";

		let exec_time = performance.now();
		let new_render = this.#fun();
		if (isPromise(new_render)) {
			new_render = await new_render;
		}
		exec_time = performance.now() - exec_time;
		if (new_render != null) this.append(new_render);
		_debug_send(this, "update", exec_time);

		// POST RENDER PHASE
		this.#renderStep = "post render";

		// if they are sync they run synchronously, one after the other, then they are awaited - no fail here
		const pr = await Promise.allSettled(
			this.#post_renders.map(promiseWrap),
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
			this.#renderStep = "free";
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
	 */
	async #fallback(err) {
		log("error", this.#renderStep, err);
		this.#renderStep = "failed";

		let boundary = jsPlusComp.#findSharedNode(this, "_$$_on_fail");
		let fallback;
		if (boundary) {
			try {
				const on_fail = boundary.#shared._$$_on_fail;
				fallback = on_fail.call(this, err);
				if (isPromise(fallback)) {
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
	}

	#addPostRender(fun) {
		if (this.#renderStep !== "render") {
			throw new Error("Can register post render only during rendering");
		}
		if (typeof fun !== "function") {
			throw new Error("Post render needs to be a function");
		}
		this.#post_renders.push(fun.bind(this));
	}

	#addSignal({ fun, init, equal, wait }, ...signals) {
		signals = signals.map((s) => typeof s === "number" ? this.#args[s] : s);

		const { signal, exec } = Signal.new(
			{ fun, init, equal, addTask: (p) => this.#addTask(p) },
			...signals,
		);
		this.#cleanups.push(() => signal.del());
		return wait ? exec.then(() => signal) : signal;
	}

	#findShared(key) {
		const node = jsPlusComp.#findSharedNode(this.parentNode, key);
		return node ? node.#shared[key] : undefined;
	}

	/**
	 * Find a node having a shared state with a certain key.
	 *
	 * @param {Node} node
	 * @param {string | Symbol} key string or symbol to search as a owned property in the shared states
	 * @returns {Node | undefined} node whose shared state has the key, otherwise undefined
	 */
	static #findSharedNode(node, key) {
		while (
			node &&
			!(
				node instanceof jsPlusComp &&
				node.#shared &&
				Object.hasOwn(node.#shared, key)
			)
		) {
			node = node.parentNode;
		}
		return node;
	}
}
customElements.define("jsplus-", jsPlusComp);

////////////////////////////////////////////////// STATE API

class StateAPI {
	#component;
	#renderStep;
	#addPostRender;
	#addSignal;
	#shared;
	#findShared;

	constructor(props) {
		this.#component = props.component;
		this.#renderStep = props.renderStep;
		this.#addPostRender = props.addPostRender;
		this.#addSignal = props.addSignal;
		this.#shared = props.shared;
		this.#findShared = props.findShared;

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
	get renderStep() {
		return this.#renderStep();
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
	findShared(key) {
		return this.#findShared(key);
	}

	/**
	 * Register a function to post render actions
	 *
	 * @param {function(): any} fun
	 */
	postRender(fun) {
		return this.#addPostRender(fun);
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
		return this.#addSignal({ fun, init, equal, wait }, ...signals);
	}
}

Object.setPrototypeOf(StateAPI, _$$.prototype);
Object.freeze(StateAPI.prototype);
Object.freeze(StateAPI);

////////////////////////////////////////////////// SIGNALS

class Signal {
	#addTask;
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
	 * @param {function(function())} props.addTask function used to add to the flow, defaults to f => f()
	 * @param {boolean} wait set to true to return a promise that resolves into the signal after running
	 * @param {Array} add_to array to add the current signal to
	 * @param {...Signal} signals list of signals fun depends on
	 * @returns {{signal: Signal, exec: Promise<undefined>}} return signal and the promise that fullfils after run
	 */
	static new({ fun, init, equal, addTask }, ...signals) {
		const signal = new Signal({ fun, init, equal, addTask }, ...signals);
		const exec = signal.#run(new Set());
		return { signal, exec };
	}

	constructor(
		{ fun = ident, init, equal = Object.is, addTask = (f) => f() },
		...signals
	) {
		if (typeof fun !== "function") {
			throw new Error("Can only pass a function");
		}
		if (signals.some((s) => !(s instanceof Signal))) {
			throw new Error("Signals can only depend on other signals");
		}
		if (isPromise(init)) {
			throw new Error("Initial value cannot be a promise");
		}
		this.#addTask = addTask;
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
		const signals = this.#signals;
		this.#signals = [];
		signals.forEach((s) => s.#derived.delete(this));

		// delete iteratively child signals
		const derived = this.#derived;
		this.#derived = new Set();
		derived.forEach((s) => s.del());
	}

	/**
	 * Triggers a re-run of the signals and downstream dependent signals.
	 * When the signal is a root signal, can pass a new variable, when it's a dependent signal, it will be ignored.
	 *
	 * @param {any} init new starting value
	 */
	set(init) {
		if (isPromise(init)) {
			throw new Error("Initial value cannot be a promise");
		}
		Signal.#scheduleRun(new Set([this]), init);
	}

	/**
	 * Add runner to the scheduler.
	 * The scheduler is ofter either f => f() or the scheduler of the component (#addTask).
	 * Duplicate tasks don't rerun.
	 *
	 * @param {Set<Signal>} queue queue of scheduled signals
	 * @param {any} init a new initial value
	 */
	static #scheduleRun(queue, init) {
		// if the queue is non-empty, schedule a run using its own scheduler
		if (queue.size) {
			// popleft and schedule execution
			const [sig] = queue.values();
			queue.delete(sig);
			sig.#addTask(() => sig.#run(queue, init));
		}
	}

	/**
	 * Main execution function, it propagates the signal starting from "this".
	 * During the execution, derived signals' arguments are other signals whereas for the first signal, if it's root we can pass an new element as the initial value.
	 *
	 * @param {Set<Signal>} queue
	 * @param {any} init
	 */
	async #run(queue, init = this.#val) {
		const args = !this.len ? [init] : this.#signals.map((s) => s.get);
		let new_val = this.#fun(...args);
		// await only if necessary
		if (isPromise(new_val)) {
			new_val = await new_val;
		}

		// register new value, and if changed add new signals
		const equal = this.#equal(new_val, this.#val);
		this.#val = new_val;
		if (!equal) this.#derived.forEach((s) => queue.add(s));

		Signal.#scheduleRun(queue);
	}
}

Object.freeze(Signal.prototype);
Object.freeze(Signal);

export { _$$, Signal };

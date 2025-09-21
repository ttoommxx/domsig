import {
	is_promise,
	jsPlusConnect,
	log,
	noop,
	promise_wrap,
} from "../src/utils.js";

////////////////////////////////////////////////// DEBUGGING TOOLS

const METADATA = new WeakMap();
let _IS_DEBUG_OPEN = false;
let _DEBUG_COUNT = 0;
/**
 * Main function used to communicate to the extension
 *
 * @param {Node} node node the event originates from
 * @param {string} action action to pass, the supported ones are: add, delete, update
 * @param {number} exec_time execution time for the render
 */
function DEBUG_send(node, action, exec_time) {
	const metadata = METADATA.get(node);
	if (action === "update") {
		metadata.renders++;
		metadata.exec_time = exec_time;
	}

	if (_IS_DEBUG_OPEN) {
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
		const iter = document.createNodeIterator(
			document,
			NodeFilter.SHOW_COMMENT,
		);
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
 * - `render`: render the new state;
 * - `find_shared`: find a shared property in a parent element, for example a symbol;
 * - `post_render`: run with a callback that will be executed after the rendering phase;
 * - `render_step`: return the current rendering phase;
 * - `stale`: stale object, can attach any property and access at any time;
 * -` shared`: state visible from other components (via `find_shared`);
 * - `shared._$$_on_fail`: error boundary, attach it a function to run when a subcomponent fails, and if it returns an element, use that in place of the current component;
 * - `signal`: create a signal and run it immediately
 *
 * @example
 * 	const DisplayCount = _$$(function(count) {
 * 		if (react.count === 10) {
 * 			throw new Error("number too high");
 * 		}
 * 		return _$`${"" + count}`;
 * 	})
 *
 * 	function Counter() {
 * 		this.shared._$$_on_fail ??= () => _$`<p>FAILURE</p>`;
 *
 * 		const count = this.signal({fun: (c) => c+1, init: 0});
 *
 * 		return _$`
 * 		<p _$on=${{click: count.set}}>
 * 			Click to increment
 * 		</p>
 * 		<p>${DisplayCount(count)}</p>
 * 		`;
 * 	}
 *
 * @param {function(this: State, ...any): any} fun any function (even async).
 * Promises according to _$.promise will be awaited, and non-nullish elements inserted.
 * @returns {function(...any): any} the function decorated to enable states.
 * Call with context _$$.state() to define a state from parent.
 */
function _$$(fun) {
	if (typeof fun !== "function") {
		throw new Error("_$$ needs to decorate a function");
	}

	return function (...args) {
		const delim_start = document.createComment("{");
		const delim_end = document.createComment("}");

		const state = new State(fun, args, delim_start, delim_end);

		const frag = document.createDocumentFragment();
		frag.append(
			delim_start,
			new jsPlusConnect(function () {
				DEBUG_send(delim_start, "add");
				DEBUG_send(delim_end, "add");
				state.render();
			}),
			delim_end,
		);
		return frag;
	};
}

const COMP = new WeakMap();

/**
 * Cleanup a node with jsPlus component in it.
 *
 * It will remove the component and then trigger the necessary cleanups.
 *
 * @param {Node} node any document node
 */
function _$$_remove(node) {
	node.remove();
	const iter = document.createNodeIterator(
		node,
		NodeFilter.SHOW_COMMENT,
	);
	let cur_node = node;
	while (cur_node) {
		if (COMP.has(cur_node)) {
			COMP.get(cur_node).cleanup();
		}
		if (METADATA.has(cur_node)) {
			DEBUG_send(cur_node, "remove");
		}
		cur_node = iter.nextNode();
	}
}

function getBetweenComment(delim_start, include = false) {
	const { end } = COMP.get(delim_start);

	const nodes = include ? [delim_start] : [];
	let node = delim_start;
	while ((node = node.nextSibling) !== end) {
		if (!node) {
			throw new Error("End delimiter not found");
		}
		nodes.push(node);
	}
	if (include) nodes.push(end);
	return nodes;
}

const SIGNALS = new WeakMap();
export class Signal {
	#add_flow;
	#fun;

	#equal;
	#signals;
	#val;

	/**
	 * @param {object} props
	 * @param {function(...any): any} props.fun signal function
	 * @param {any} props.init initial value
	 * @param {function(a, b): boolean} props.equal compare function, defaults Object.is
	 * @param {function(function())} props.add_flow function used to add to the flow, defaults to f => f()
	 * @param {boolean} wait set to true to return a promise that resolves into the signal after running
	 * @param {Array} add_to array to add the current signal to
	 * @param {...Signal} signals list of signals fun depends on
	 * @returns {{signal: Signal, exec: Promise<undefined>}} return signal and the promise that fullfils after run
	 */
	static new(
		{
			fun,
			init,
			equal = (a, b) => Object.is(a, b),
			add_flow = (f) => f(),
		},
		...signals
	) {
		const signal = new Signal({ fun, init, equal, add_flow }, ...signals);
		const exec = signal.#set(); // run it!!
		return { signal, exec };
	}

	constructor({ fun, init, equal, add_flow }, ...signals) {
		if (typeof fun !== "function") {
			throw new Error("Can only pass a function");
		}
		if (signals.some((s) => !(s instanceof Signal))) {
			throw new Error("Signals can only depend on other signals");
		}
		if (is_promise(init)) {
			throw new Error("Initial value cannot be a promise");
		}
		this.#add_flow = add_flow;
		this.#fun = fun;

		this.#val = init;
		this.#equal = equal;
		this.#signals = signals;

		signals.forEach((s) => SIGNALS.get(s).add(this));
		SIGNALS.set(this, new Set());

		Object.freeze(this);
	}

	get get() {
		return this.#val;
	}

	get len() {
		return this.#signals.length;
	}

	set(fun) {
		this.#add_flow(() => this.#set(fun));
	}

	del() {
		this.#signals.forEach((s) => SIGNALS.get(s).delete(this));
	}

	async #set(fun) {
		let new_val;
		if (this.len) {
			// dependent signals
			if (fun) {
				throw new Error("Dependent signals can only be re-evaluated");
			}
			new_val = this.#fun.call(this, ...this.#signals.map((s) => s.get));
		} else {
			if (fun) {
				this.#fun = fun;
			}
			// root signals
			new_val = this.#fun.call(this, this.#val);
		}

		if (is_promise(new_val)) {
			new_val = await new_val;
		}

		// propagate if changes
		if (!this.#equal(this.#val, new_val)) {
			this.#val = new_val;
			// the first time this run (sync) there is no SIGNALS signal!
			SIGNALS.get(this).forEach((d) => d.set());
		}
	}
}

Object.freeze(Signal.prototype);
Object.freeze(Signal);

class State {
	// states
	#stale = {};
	#shared = {};
	#signals = [];

	// render
	#args;
	#fun;
	#delim_start;

	// render internals
	#cleanups = [];
	#post_renders = [];
	#render_step = "free";
	#render_flow = Promise.resolve();

	/**
	 * @param {function(...any)} fun
	 * @param {Node} delim_start
	 * @param {Node} delim_end
	 */
	constructor(fun, args, delim_start, delim_end) {
		METADATA.set(delim_start, {
			type: "delim_start",
			name: fun.name,
			id: _DEBUG_COUNT++,
			renders: 0,
			exec_time: 0,
		});
		METADATA.set(delim_end, { type: "delim_end", id: _DEBUG_COUNT++ });

		// since we do not bind, we can actually change args at runtime!
		this.#args = args.map((s) => s instanceof Signal ? s.get : s);
		this.#fun = () => fun.call(this, ...this.#args);
		this.#delim_start = delim_start;

		// create signal for capturing changes in arguments
		let signal;
		const idx = [];
		args.forEach((s, i) => (s instanceof Signal) && idx.push(i));
		if (idx.length) {
			signal = Signal.new({
				fun: (...s_vals) => {
					this.#add_flow(() =>
						s_vals.forEach((v, i) => this.#args[idx[i]] = v)
					);
					this.render();
				},
			}, ...idx.map((i) => args[i]));
		}

		// STATES
		COMP.set(delim_start, {
			shared: this.#shared,
			cleanup: () => {
				this.#run_cleanup();
				signal?.del();
			},
			end: delim_end,
		});

		Object.freeze(this); // private methods are untouched
	}

	/////////////////////////////////// RENDERING CYCLE

	/**
	 * Add functions to the workflow.
	 *
	 * **WARNING**: to avoid async locks, NEVER return the promise render flow.
	 *
	 * @param {...function()} funs
	 */
	#add_flow(...funs) {
		if (this.#render_step === "failed") {
			throw new Error("Interacting with state after a failure");
		}
		funs.forEach((fun) => {
			this.#render_flow = this.#render_flow.then(fun);
		});
		this.#render_flow = this.#render_flow.catch((e) => this.#fallback(e));
	}

	#run_cleanup() {
		this.#render_step = "cleanup";

		const cleanup = this.#cleanups.reverse().map(promise_wrap);
		this.#signals.forEach((s) => s.del());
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

		// REPLACE OLD WITH NEW RENDER
		getBetweenComment(this.#delim_start).forEach(_$$_remove);
		if (new_render != null) {
			this.#delim_start.after(new_render);
		}
		DEBUG_send(this.#delim_start, "update", exec_time);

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
	 * @returns {Promise}
	 */
	async #fallback(err) {
		log("error", this.#render_step, err);
		this.#render_step = "failed";

		let boundary = find_shared_node(this.#delim_start, "_$$_on_fail");
		let fallback;
		if (boundary) {
			try {
				const on_fail = COMP.get(boundary).shared._$$_on_fail;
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
			boundary = this.#delim_start;
		}
		// replacing with fallback if it exists
		log("debug", "error-fallback", "unmounting component");
		if (fallback != null) {
			boundary.before(fallback);
		}
		getBetweenComment(boundary, true).forEach(_$$_remove);

		return new Promise(noop); // pending promise, stop the chain
	}

	/**
	 * Schedule render of the component. The function is asynchronous to await on async components and do state batching.
	 * The batching is done via microqueue. If the render fails, a fallback component is used instead.
	 */
	render() {
		this.#add_flow(
			() => this.#run_cleanup(),
			() => this.#render(),
			() => this.#render_step = "free",
		);
	}

	/**
	 * Register a function to post render actions
	 *
	 * @param {function(): any} fun
	 */
	post_render(fun) {
		if (this.#render_step !== "render") {
			throw new Error("Can register post render only during rendering");
		}
		if (typeof fun !== "function") {
			throw new Error("Post render needs to be a function");
		}
		this.#post_renders.push(fun.bind(this));
	}

	/**
	 * @returns {string} rendering step
	 */
	get render_step() {
		return this.#render_step;
	}

	/////////////////////////////////// STATES

	/**
	 * Given an identifier, such as a string or a symbol, find the closest parent whose state has such symbol.
	 * This can be used to communicate with other objects outside of jsPlus.
	 *
	 * @param {Symbol | string} key property key, such as symbol or string
	 * @returns {any} the property of the state if found otherwise undefined
	 */

	find_shared(key) {
		const immediate_parent = this.#delim_start.previousSibling ??
			this.#delim_start.parentNode;
		const node = find_shared_node(immediate_parent, key);
		return COMP.get(node)?.shared[key];
	}

	/**
	 * @returns {object} shared object - can be reached by children component
	 */
	get shared() {
		return this.#shared;
	}

	/**
	 * @returns {object} stale object - persist between renders
	 */
	get stale() {
		return this.#stale;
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
		// for (let i = 0; i < signals.length; i++) { // TODO: chagne this after merging with the website
		// 	const val = signals[i]
		// 	if (typeof val === "number") {
		// 		const arg_sig = this.#args[val];
		// 		signals[
		// 	}
		// }
		const add_flow = (p) => this.#add_flow(p);
		const { signal, exec } = Signal.new(
			{ fun, init, equal, add_flow, wait, add_to: this.#signals },
			...signals,
		);
		this.#signals.push(signal);
		return wait ? exec.then(() => signal) : signal;
	}
}

// set prototype to _$$ and freeze => immutable methods and this is instance of _$$
Object.setPrototypeOf(State.prototype, _$$.prototype);
Object.freeze(State.prototype);
Object.freeze(State);

// SHARED STATES

/**
 * Find a node having a shared state with a certain key.
 *
 * @param {Node} node
 * @param {string | Symbol} key string or symbol to search as a owned property in the shared states
 * @returns {Node | undefined} node whose shared state has the key, otherwise undefined
 */
function find_shared_node(node, key) {
	for (const parent of iter_parents(node)) {
		if (COMP.has(parent) && key in COMP.get(parent).shared) {
			return parent;
		}
	}
}

/**
 * To find a parent, following this algorithm: iterate through previous siblings.
 *
 * @param {Node} node can be any node
 * @returns {Iterable<Node>}
 */
function* iter_parents(node) {
	const comments = new Set();
	while (node) {
		if (METADATA.has(node)) { // both delim_start and delim_end have metadata
			comments.add(node);
			// If delim_start and have not met its delim_end, then it's a parent because it's in between
			const end = COMP.get(node)?.end;
			if (end && !comments.has(end)) {
				yield node;
			}
		}
		// previous sibling, and if not found then parent
		node = node.previousSibling ?? node.parentNode;
	}
}

export { _$$, _$$_remove };

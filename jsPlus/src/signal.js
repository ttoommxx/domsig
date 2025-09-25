import { is_promise, noop } from "./utils.js";

const SIGNALS = new WeakMap();

class Signal {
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
	static new({ fun, init, equal, add_flow }, ...signals) {
		const signal = new Signal({ fun, init, equal, add_flow }, ...signals);
		const exec = signal.#set();
		return { signal, exec };
	}

	constructor(
		{
			fun = noop,
			init,
			equal = (a, b) => Object.is(a, b),
			add_flow = (f) => f(),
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
		// remove reference from parents
		this.#signals.forEach((s) => SIGNALS.get(s).delete(this));
		// remove signals children
		SIGNALS.get(this).forEach((s) => s.del());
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
		if (!this.#equal(new_val, this.#val)) {
			this.#val = new_val;
			// the first time this run (sync) there is no SIGNALS signal!
			SIGNALS.get(this).forEach((d) => d.set());
		}
	}
}

Object.freeze(Signal.prototype);
Object.freeze(Signal);

export { Signal };

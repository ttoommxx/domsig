import { ident, isPromise } from "./utils.js";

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

export { Signal };

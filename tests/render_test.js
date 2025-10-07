import { assert, assertEquals } from "@std/assert";
import jsPlus, { delay } from "./setup_DOM.js";

// RENDERING

Deno.test(async function render() {
	const { _$, _$$ } = jsPlus;

	let render = false;
	const com = _$$(function () {
		render = true;
		return _$`<p>ciao</p>`;
	})();
	document.body.append(com);
	await delay();

	assert(render);
});

Deno.test(async function post_render() {
	const { _$, _$$ } = jsPlus;

	let post_render = false;
	const com = _$$(function () {
		this.post_render(() => {
			post_render = true;
		});
	})();
	document.body.append(com);
	await delay();

	assert(post_render);
});

Deno.test(async function multi_ordered_post_render() {
	const { _$, _$$ } = jsPlus;

	let post_render = 0;
	const com = _$$(function () {
		this.post_render(() => {
			if (post_render == 0) {
				post_render = 1;
			}
		});
		this.post_render(() => {
			if (post_render == 1) {
				post_render = 2;
			}
		});
	})();
	document.body.append(com);
	await delay();

	assertEquals(post_render, 2);
});

// CLEANUP

Deno.test(async function cleanup() {
	const { _$, _$$ } = jsPlus;

	let cleaned = false;
	const com = _$$(function () {
		this.post_render(() => () => cleaned = true);
	})();
	document.body.append(com);
	await delay();

	document.body.replaceChildren();
	await delay();

	assert(cleaned);
});

Deno.test(async function multi_cleanup() {
	const { _$, _$$ } = jsPlus;

	let cleaned = 0;
	const com = _$$(function () {
		this.post_render(() => () => {
			if (cleaned == 1) {
				cleaned = 2;
			}
		});
		this.post_render(() => () => {
			if (cleaned == 0) {
				cleaned = 1;
			}
		});
	})();
	document.body.append(com);
	await delay();

	document.body.replaceChildren();
	await delay();

	assertEquals(cleaned, 2);
});

// ASYNC RENDER

Deno.test(async function post_render_delay() {
	const { _$, _$$ } = jsPlus;

	let p_render = false;
	const com = _$$(function () {
		this.post_render(() =>
			delay().then(() => {
				p_render = true;
			})
		);
	})();
	document.body.append(com);
	await delay(1);

	assert(p_render);
});

// FAILURES

Deno.test(async function fail_render() {
	const { _$, _$$ } = jsPlus;

	const com = _$$(function () {
		throw new Error("err");
	})();
	document.body.append(com);
	await delay();

	const nodes = [...document.body.childNodes];
	assertEquals(nodes.length, 0);
});

Deno.test(async function fail_post_render() {
	const { _$, _$$ } = jsPlus;

	const com = _$$(function () {
		this.post_render(() => {
			throw new Error("err");
		});
	})();
	document.body.append(com);
	await delay();

	const nodes = [...document.body.childNodes];
	assertEquals(nodes.length, 0);
});

Deno.test(async function fail_child_only() {
	const { _$, _$$ } = jsPlus;

	let parent_failed = false;
	let child_failed = false;
	let p_signal;

	const sub_com = _$$(function (_p_signal) {
		// this gets triggered
		this.shared._$$_on_fail = () => child_failed = true;
		this.signal({
			fun: (c) => {
				if (c == 2) throw new Error("fail");
			},
		}, 0);
	});

	const com = _$$(function () {
		// this does not get triggered, child catched the error
		this.shared._$$_on_fail = () => parent_failed = true;

		p_signal = this.signal({ fun: (c) => ++c, init: 0 });
		return _$`${sub_com(p_signal)}`;
	})();

	document.body.append(com);
	await delay();

	p_signal.set();
	await delay();
	assert(!parent_failed);
	assert(child_failed);
});

// RENDER STEP

Deno.test(async function render_steps() {
	const { _$, _$$ } = jsPlus;

	let step_render = false;
	let step_post_render = false;
	let step_cleanup = false;

	let ref;
	const com = _$$(function () {
		step_render = this.render_step === "render";

		this.post_render(() => {
			step_post_render = this.render_step === "post render";
			return () => {
				step_cleanup = this.render_step === "cleanup";
			};
		});

		ref = () => {
			assertEquals(this.render_step, "free");
		};
	})();
	document.body.append(com);
	await delay();

	assert(step_render);
	assert(step_post_render);
	ref();

	// check cleanup now, this will override ref
	document.body.replaceChildren();
	await delay();
	assert(step_cleanup);
});

// SIGNAL AND RENDERING

Deno.test(async function signal_no_change_div() {
	const { _$$, _$ } = jsPlus;

	let signal;
	const ref = {};

	const sub_com = _$$(function (_text) {
		const sig_text = this.signal({ fun: (t) => t }, 0);
		return _$`<div>${sig_text}</div>`;
	});

	const com = _$$(function () {
		signal = this.signal({ init: "ciao" });
		return _$`<p _$ref=${ref}>${sub_com(signal)}</p>`;
	})();

	document.body.append(com);
	await delay();

	const init_child = ref.get;
	signal.set("hello");

	await delay();

	assertEquals(init_child, ref.get);
	assertEquals(ref.get.textContent, "hello");
});

Deno.test(async function signal_queue() {
	const { _$$, _$ } = jsPlus;

	let sig_val;
	const com = _$$(async function () {
		const sig_text = this.signal({ fun: (c) => ++c, init: 0 });
		sig_text.set();

		// yield back control to the event loop, signal.set() should queue it!
		await Promise.resolve();

		sig_val = sig_text.get;
	})();

	document.body.append(com);
	await delay();

	assertEquals(sig_val, 1);
});

Deno.test(async function signal_fail() {
	const { _$$, _$ } = jsPlus;

	let failed = false;
	let sig_child;

	const sub_com = _$$(function () {
		sig_child = this.signal({
			fun: (c) => {
				if (c === 1) throw new Error("bad");
				return ++c;
			},
			init: 0,
		});
	});

	const com = _$$(function () {
		this.shared._$$_on_fail = () => failed = true;
		return _$`<p>${sub_com()}</p>`;
	})();

	document.body.append(com);
	await delay();

	sig_child.set();
	await delay();

	assert(failed);
});

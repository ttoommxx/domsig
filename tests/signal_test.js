import { assert, assertEquals } from "@std/assert";
import jsPlus, { async_jump, delay } from "./setup_DOM.js";

// TYPES

Deno.test(async function dependency_diamond() {
	const { _$$ } = jsPlus;

	let err_function;
	const com = _$$(function () {
		try {
			this.signal({ fun: 1 });
		} catch (e) {
			err_function = e;
		}
	})();

	let err_signals;
	const com2 = _$$(function () {
		try {
			this.signal({ fun: () => {} }, 1);
		} catch (e) {
			err_signals = e;
		}
	})();

	document.body.append(com, com2);

	await delay();
	assert(err_function);
	assert(err_signals);
});

// CREATE

Deno.test(async function dependency_simple() {
	const { _$$ } = jsPlus;

	let value;

	const com = _$$(function () {
		const sig_root = this.signal({ fun: () => 1 });
		const sig_der_1 = this.signal({ fun: (s) => s + 1 }, sig_root);
		const sig_der_2 = this.signal({ fun: (s) => s + 1 }, sig_der_1);
		value = sig_der_2.get;
	})();
	document.body.append(com);

	await delay();
	assertEquals(value, 3);
});

// remember, for more than 1 variable we batch in microqueue!
Deno.test(async function dependency_diamond() {
	const { _$$ } = jsPlus;

	let value;
	const com = _$$(function () {
		const sig_root = this.signal({ fun: () => 1 });
		const sig_der_1_1 = this.signal({ fun: (s) => s + 1 }, sig_root);
		const sig_der_1_2 = this.signal({ fun: (s) => s + 3 }, sig_root);
		const sig_der_2 = this.signal(
			{ fun: (s1, s2) => s1 + s2 },
			sig_der_1_1,
			sig_der_1_2,
		);
		value = sig_der_2.get;
	})();
	document.body.append(com);

	await delay();

	assertEquals(value, 6);
});

// DEPENDENCY

Deno.test(async function self_dependency() {
	const { _$$ } = jsPlus;

	let sig;
	const com = _$$(function () {
		sig = this.signal({ fun: () => 1 });
		sig.set((cur) => ++cur);
	})();
	document.body.append(com);

	await delay();

	assertEquals(sig.get, 2);
});

Deno.test(async function self_dependency2() {
	const { _$$ } = jsPlus;

	let sig;
	const com = _$$(function () {
		sig = this.signal({ fun: (cur) => (cur ?? 0) + 1 });
		sig.set();
	})();
	document.body.append(com);

	await delay();

	assertEquals(sig.get, 2);
});

Deno.test(async function dependency_simple() {
	const { _$$ } = jsPlus;

	let sig_der_1;
	const com = _$$(function () {
		const sig_root = this.signal({ fun: () => 1 });
		sig_der_1 = this.signal({ fun: (s) => s + 1 }, sig_root);

		sig_root.set(() => 2);
	})();
	document.body.append(com);

	await delay();

	assertEquals(sig_der_1.get, 3);
});

Deno.test(async function dependency_multi() {
	const { _$$ } = jsPlus;

	let sig_der_1;
	const com = _$$(function () {
		const sig_root_1 = this.signal({ fun: () => 1 });
		const sig_root_2 = this.signal({ fun: () => 3 });
		sig_der_1 = this.signal(
			{ fun: (s1, s2) => s1 + s2 },
			sig_root_1,
			sig_root_2,
		);

		sig_root_1.set(() => 2);
	})();
	document.body.append(com);

	await delay();

	assertEquals(sig_der_1.get, 5);
});

Deno.test(async function dependency_multi_no_change() {
	const { _$$ } = jsPlus;

	let runs = 0;
	const com = _$$(function () {
		const sig_root_1 = this.signal({ fun: () => 1 });
		const sig_root_2 = this.signal({ fun: () => 3 });
		const sig_der_1 = this.signal(
			{ fun: (s1, s2) => s1 + s2 },
			sig_root_1,
			sig_root_2,
		);

		this.signal({
			fun: () => {
				runs++;
				return -1;
			},
		}, sig_der_1);

		sig_root_1.set(() => 2);
		sig_root_2.set(() => 2);
	})();
	document.body.append(com);

	await delay();

	assertEquals(runs, 1);
});

// ASYNC

Deno.test(async function one_async() {
	const { _$$ } = jsPlus;

	let sig_dep;
	const com = _$$(function () {
		const sig_root = this.signal({
			fun: () => async_jump(2).then(() => 5),
		});
		sig_dep = this.signal({ fun: (s) => s + 1 }, sig_root);
	})();
	document.body.append(com);

	await delay();

	assertEquals(sig_dep.get, 6);
});

Deno.test(async function two_async() {
	const { _$$ } = jsPlus;

	let sig_dep;
	const com = _$$(function () {
		const sig_root = this.signal({
			fun: () => async_jump(2).then(() => 5),
		});
		sig_dep = this.signal(
			{ fun: (s) => async_jump(2).then(() => s + 1) },
			sig_root,
		);
	})();
	document.body.append(com);

	await delay();

	assertEquals(await sig_dep.get, 6);
});

// JSPLUS COMPONENT

Deno.test(async function args_simple() {
	const { _$$, _$ } = jsPlus;

	const com = _$$(function () {
		const text = this.signal({ fun: () => "ciao" });
		return _$`<p>${sub_com(text)}</p>`;
	})();

	const sub_com = _$$(function (text) {
		return text;
	});

	document.body.append(com);
	await delay();

	assertEquals(document.querySelector("p").textContent, "ciao");
});

Deno.test(async function args_multi() {
	const { _$$, _$ } = jsPlus;

	const com = _$$(function () {
		const text = this.signal({ fun: () => "ciao" });
		const num = this.signal({ fun: () => 11 });
		return _$`<p>${sub_com(text, "-", num)}</p>`;
	})();

	const sub_com = _$$(function (text, inbetween, num) {
		return `${text}${inbetween}${num}`;
	});

	document.body.append(com);
	await delay();

	assertEquals(document.querySelector("p").textContent, "ciao-11");
});

Deno.test(async function args_simple_react() {
	const { _$$, _$ } = jsPlus;

	const ref = {};
	const com = _$$(function () {
		const text = this.signal({ fun: () => "ciao" });
		text.set(() => "hello");

		return _$`<p _$ref=${ref}>${sub_com(text)}</p>`;
	})();
	const sub_com = _$$(function (text) {
		return text;
	});

	document.body.append(com);
	await delay();

	// check that the text has changed but the node is intact
	assertEquals(ref.get.textContent, "hello");
});

// COMPONENT FAIL

Deno.test(async function component_fail() {
	const { _$$, _$ } = jsPlus;

	let has_failed = false;
	const com = _$$(async function () {
		this.shared._$$_on_fail = () => (has_failed = true);
		await this.signal({
			fun: () => {
				throw new Error("fail");
			},
			wait: true,
		});
	})();

	document.body.append(com);
	await delay();

	assert(has_failed);
});

// COMPONENT CLEANUP

Deno.test(async function cleanup() {
	const { _$$, _$ } = jsPlus;

	let parent_sig;
	const com = _$$(function () {
		let c = 0;
		const signal = this.signal({ fun: () => ++c });
		parent_sig = signal;
		return _$`<div>${sub_com({ signal })}`;
	})();

	let render;
	let global_count = 0;
	const sub_com = _$$(function ({ signal }) {
		this.signal({ fun: () => ++global_count }, signal);
		render = () => this.render();
	});

	document.body.append(com);
	await delay();
	assertEquals(global_count, 1);

	render();
	await delay();
	assertEquals(global_count, 2);

	parent_sig.set();
	await delay();
	assertEquals(global_count, 3);
	// if it did not cleanup, it would rerun BOTH signals resulting in 4, not 3
});

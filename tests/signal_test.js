import { assert, assertEquals, assertThrows } from "@std/assert";
import jsPlus, { async_jump, delay } from "./setup_DOM.js";

// TYPES

Deno.test(async function dependency_diamond() {
	const { _$$ } = jsPlus;

	let err_function;
	const com = _$$(function () {
		try {
			this._$$_signal({ fun: 1 });
		} catch (e) {
			err_function = e;
		}
	})();

	let err_signals;
	const com2 = _$$(function () {
		try {
			this._$$_signal({ fun: () => {} }, 1);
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

// Deno.test(function dependency_simple() {
// 	const { Signal } = jsPlus;

// 	const sig_root = new Signal({ fun: () => 1 });
// 	const sig_der_1 = new Signal({ fun: (s) => s + 1 }, sig_root);
// 	const sig_der_2 = new Signal({ fun: (s) => s + 1 }, sig_der_1);

// 	assertEquals(sig_der_2.get, 3);
// });

// // remember, for more than 1 variable we batch in microqueue!
// Deno.test(async function dependency_diamond() {
// 	const { Signal } = jsPlus;

// 	const sig_root = new Signal({ fun: () => 1 });
// 	const sig_der_1_1 = new Signal({ fun: (s) => s + 1 }, sig_root);
// 	const sig_der_1_2 = new Signal({ fun: (s) => s + 3 }, sig_root);
// 	const sig_der_2 = new Signal(
// 		{ fun: (s1, s2) => s1 + s2 },
// 		sig_der_1_1,
// 		sig_der_1_2,
// 	);

// 	await delay();

// 	assertEquals(sig_der_2.get, 6);
// });

// // DEPENDENCY

// Deno.test(function self_dependency() {
// 	const { Signal } = jsPlus;

// 	const sig = new Signal({ fun: () => 1 });
// 	sig.set((cur) => ++cur);

// 	assertEquals(sig.get, 2);
// });

// Deno.test(function self_dependency2() {
// 	const { Signal } = jsPlus;

// 	const sig = new Signal({ fun: (cur) => (cur ?? 0) + 1 });
// 	sig.set();

// 	assertEquals(sig.get, 2);
// });

// Deno.test(async function dependency_simple() {
// 	const { Signal } = jsPlus;

// 	const sig_root = new Signal({ fun: () => 1 });
// 	const sig_der_1 = new Signal({ fun: (s) => s + 1 }, sig_root);

// 	sig_root.set(() => 2);

// 	await delay();

// 	assertEquals(sig_der_1.get, 3);
// });

// Deno.test(async function dependency_multi() {
// 	const { Signal } = jsPlus;

// 	const sig_root_1 = new Signal({ fun: () => 1 });
// 	const sig_root_2 = new Signal({ fun: () => 3 });
// 	const sig_der_1 = new Signal(
// 		{ fun: (s1, s2) => s1 + s2 },
// 		sig_root_1,
// 		sig_root_2,
// 	);

// 	sig_root_1.set(() => 2);

// 	await delay();

// 	assertEquals(sig_der_1.get, 5);
// });

// // Deno.test(async function dependency_multi_no_change() {
// // 	const { Signal } = jsPlus;

// // 	const sig_root_1 = new Signal({ fun: () => 1 });
// // 	const sig_root_2 = new Signal({ fun: () => 3 });
// // 	const sig_der_1 = new Signal(
// // 		{ fun: (s1, s2) => s1 + s2 },
// // 		sig_root_1,
// // 		sig_root_2,
// // 	);

// // 	await delay();

// // 	let runs = 0;
// // 	new Signal({
// // 		fun: () => {
// // 			runs++;
// // 			return -1;
// // 		},
// // 	}, sig_der_1);

// // 	await delay();

// // 	sig_root_1.set(() => 2);
// // 	sig_root_2.set(() => 2);

// // 	await delay();

// // 	assertEquals(runs, 1);
// // });

// // ASYNC

// Deno.test(async function one_async() {
// 	const { Signal } = jsPlus;

// 	const sig_root = new Signal({ fun: () => async_jump(2).then(() => 5) });
// 	const sig_dep = new Signal({ fun: (s) => s + 1 }, sig_root);

// 	await delay();

// 	assertEquals(sig_dep.get, 6);
// });

// Deno.test(async function two_async() {
// 	const { Signal } = jsPlus;

// 	const sig_root = new Signal({ fun: () => async_jump(2).then(() => 5) });
// 	const sig_dep = new Signal(
// 		{ fun: (s) => async_jump(2).then(() => s + 1) },
// 		sig_root,
// 	);

// 	await delay();

// 	assertEquals(await sig_dep.get, 6);
// });

// // JSPLUS COMPONENT

// Deno.test(async function args_simple() {
// 	const { Signal, _$$, _$ } = jsPlus;

// 	const com = _$$(function () {
// 		const text = new Signal({ fun: () => "ciao" });
// 		return _$`<p>${sub_com(text)}</p>`;
// 	})();

// 	const sub_com = _$$(function (text) {
// 		return text;
// 	});

// 	document.body.append(com);
// 	await delay();

// 	assertEquals(document.querySelector("p").textContent, "ciao");
// });

// Deno.test(async function args_multi() {
// 	const { Signal, _$$, _$ } = jsPlus;

// 	const com = _$$(function () {
// 		const text = new Signal({ fun: () => "ciao" });
// 		const num = new Signal({ fun: () => 11 });
// 		return _$`<p>${sub_com(text, "-", num)}</p>`;
// 	})();

// 	const sub_com = _$$(function (text, inbetween, num) {
// 		return `${text}${inbetween}${num}`;
// 	});

// 	document.body.append(com);
// 	await delay();

// 	assertEquals(document.querySelector("p").textContent, "ciao-11");
// });

// Deno.test(async function args_simple_react() {
// 	const { Signal, _$$, _$ } = jsPlus;

// 	const text = new Signal({ fun: () => "ciao" });
// 	const com = _$$(function () {
// 		return _$`<p>${sub_com(text)}</p>`;
// 	})();

// 	const sub_com = _$$(function (text) {
// 		return text;
// 	});

// 	document.body.append(com);
// 	await delay();

// 	const node = document.querySelector("p");

// 	text.set(() => "hello");
// 	await delay();

// 	// check that the text has changed but the node is intact
// 	assertEquals(node.textContent, "hello");
// 	assertEquals(node, document.querySelector("p"));
// });

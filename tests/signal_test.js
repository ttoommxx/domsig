import { assertEquals, assertThrows } from "@std/assert";
import jsPlus, { async_jump, delay } from "./setup_DOM.js";

// TYPES

Deno.test(function dependency_diamond() {
	const { Signal } = jsPlus;

	assertThrows(() => new Signal(1));
	assertThrows(() => new Signal(() => {}, 1));
});

// CREATE

Deno.test(async function dependency_simple() {
	const { Signal } = jsPlus;

	const sig_root = new Signal(() => 1);
	const sig_der_1 = new Signal((s) => s + 1, sig_root);
	const sig_der_2 = new Signal((s) => s + 1, sig_der_1);

	await delay();

	assertEquals(sig_der_2.get(), 3);
});

Deno.test(async function dependency_diamond() {
	const { Signal } = jsPlus;

	const sig_root = new Signal(() => 1);
	const sig_der_1_1 = new Signal((s) => s + 1, sig_root);
	const sig_der_1_2 = new Signal((s) => s + 3, sig_root);
	const sig_der_2 = new Signal((s1, s2) => s1 + s2, sig_der_1_1, sig_der_1_2);

	await delay();

	assertEquals(sig_der_2.get(), 6);
});

// // UPDATES

Deno.test(async function dependency_simple() {
	const { Signal } = jsPlus;

	const sig_root = new Signal(() => 1);
	const sig_der_1 = new Signal((s) => s + 1, sig_root);

	sig_root.set(() => 2);

	await delay();

	assertEquals(sig_der_1.get(), 3);
});

Deno.test(async function dependency_multi() {
	const { Signal } = jsPlus;

	const sig_root_1 = new Signal(() => 1);
	const sig_root_2 = new Signal(() => 3);
	const sig_der_1 = new Signal((s1, s2) => s1 + s2, sig_root_1, sig_root_2);

	sig_root_1.set(() => 2);

	await delay();

	assertEquals(sig_der_1.get(), 5);
});

Deno.test(async function dependency_multi_no_change() {
	const { Signal } = jsPlus;

	const sig_root_1 = new Signal(() => 1);
	const sig_root_2 = new Signal(() => 3);
	const sig_der_1 = new Signal((s1, s2) => s1 + s2, sig_root_1, sig_root_2);

	await delay();

	let runs = 0;
	new Signal(() => {
		runs++;
		return -1;
	}, sig_der_1);

	await delay();

	sig_root_1.set(() => 2);
	sig_root_2.set(() => 2);

	await delay();

	assertEquals(runs, 1);
});

// ASYNC

Deno.test(async function long_wait() {
	const { Signal } = jsPlus;

	const sig_root = new Signal(() => async_jump(2).then(() => 5));
	const sig_dep = new Signal((s) => s + 1, sig_root);

	await delay();

	assertEquals(sig_dep.get(), 6);
});

Deno.test(async function long_wait() {
	const { Signal } = jsPlus;

	const sig_root = new Signal(() => async_jump(2).then(() => 5));
	const sig_dep = new Signal((s) => s + 1, sig_root);

	await delay();

	assertEquals(sig_dep.get(), 6);
});

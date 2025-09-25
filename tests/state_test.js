import { assert, assertEquals, assertThrows } from "@std/assert";
import jsPlus, { delay } from "./setup_DOM.js";

// TYPE CHECKS

// Deno.test(async function this_checks() { // TODO: shall I add this again?
// 	const { _$, _$$ } = jsPlus;

// 	let context;

// 	const com = _$$(function () {
// 		context = this;
// 	})();
// 	document.body.append(com);
// 	await delay();

// 	// check inheritance
// 	assert(context instanceof _$$);
// 	// check that overriding public methods throws
// 	assertThrows(() => (context.render = () => {}));
// 	// check that it is not extensible
// 	assertThrows(() => (context[Symbol()] = "hello"));
// });

// SHARED

Deno.test(async function find_shared() {
	const { _$, _$$ } = jsPlus;

	const sym = Symbol();
	let success = false;
	const sub_com = _$$(function () {
		this.find_shared(sym)();
	})();
	const com = _$$(function () {
		this.shared[sym] = () => success = true;
		return _$`<div>${sub_com}</div>`;
	})();
	document.body.append(com);
	await delay();

	assert(success);
});

// below is like this:
// true => {false, * => origin, false}
Deno.test(async function find_shared_complex() {
	const { _$, _$$ } = jsPlus;

	const sym = Symbol();
	let success = false;
	const sub_com_1 = _$$(function () {
		this.shared[sym] = () => success = false;
	})();
	const sub_com_2 = _$$(function () {
		// fake shared state, with string rather than symbol
		this.shared["sym"] = () => success = false;
		return _$`<div>${sub_sub_com}</div>`;
	})();
	const sub_sub_com = _$$(function () {
		this.find_shared(sym)();
	})();
	const sub_com_3 = _$$(function () {
		this.shared[sym] = () => success = false;
	})();

	const com = _$$(function () {
		this.shared[sym] = () => success = true;
		return _$`<div>${sub_com_1}${sub_com_2}${sub_com_3}</div>`;
	})();
	document.body.append(com);
	await delay();

	assert(success);
});

Deno.test(async function error_boundary() {
	const { _$, _$$ } = jsPlus;

	let err;
	const sub_com = _$$(function () {
		throw new Error("err");
	})();
	const com = _$$(function () {
		this.shared._$$_on_fail = (e) => {
			err = e.message;
		};
		return _$`<div>${sub_com}</div>`;
	})();
	document.body.append(com);
	await delay();

	assertEquals(err, "err");
});

// DELIMITERS

Deno.test(async function component() {
	const { _$, _$$ } = jsPlus;

	const com = _$$(function () {})();
	document.body.append(com);
	await delay();

	const nodes = [...document.body.childNodes];
	assertEquals(nodes.length, 2);
});

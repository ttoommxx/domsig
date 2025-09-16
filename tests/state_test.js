import { assert, assertEquals, assertThrows } from "@std/assert";
import jsPlus, { delay } from "./setup_DOM.js";

// TYPE CHECKS

Deno.test(async function this_checks() {
	const { _$, _$$ } = jsPlus;

	let context;

	const com = _$$(function () {
		context = this;
	})();
	document.body.append(com);
	await delay();

	// check inheritance
	assert(context instanceof _$$);
	// check that overriding public methods throws
	assertThrows(() => (context._$$_render = () => {}));
	// check that it is not extensible
	assertThrows(() => (context[Symbol()] = "hello"));
});

// SHARED

Deno.test(async function find_shared() {
	const { _$, _$$ } = jsPlus;

	const sym = Symbol();
	let success = false;
	const sub_com = _$$(function () {
		this._$$_find_shared(sym)();
	})();
	const com = _$$(function () {
		this._$$_shared[sym] = () => success = true;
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
		this._$$_shared[sym] = () => success = false;
	})();
	const sub_com_2 = _$$(function () {
		// fake shared state, with string rather than symbol
		this._$$_shared["sym"] = () => success = false;
		return _$`<div>${sub_sub_com}</div>`;
	})();
	const sub_sub_com = _$$(function () {
		this._$$_find_shared(sym)();
	})();
	const sub_com_3 = _$$(function () {
		this._$$_shared[sym] = () => success = false;
	})();

	const com = _$$(function () {
		this._$$_shared[sym] = () => success = true;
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
		this._$$_shared._$$_on_fail = (e) => {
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

	const node = [...document.body.childNodes];
	assertEquals(node.length, 2);
});

// STALE

Deno.test(async function stale_state() {
	const { _$, _$$ } = jsPlus;

	let render;
	let count;
	const com = _$$(function () {
		render = () => this._$$_render();
		this._$$_stale.count ??= 1;
		this._$$_post_render(() => {
			count = ++this._$$_stale.count;
		});
	})();
	document.body.append(com);

	await delay();

	render();
	await delay();

	assertEquals(count, 3);
});

// REACT

// Deno.test(async function react_stale() {
// 	const { _$, _$$ } = jsPlus;

// 	let count;
// 	const com = _$$(function () {
// 		this._$$_stale.count ??= 1;
// 		count = this._$$_stale.count;
// 		this._$$_post_render(() => {
// 			if (count == 1) {
// 				this._$$_react.count++;
// 			}
// 		});
// 	})();
// 	document.body.append(com);

// 	await delay();

// 	assertEquals(count, 2);
// });

// Deno.test(async function define_react() {
// 	const { _$, _$$ } = jsPlus;

// 	let ret;
// 	const com = _$$(function () {
// 		this._$$_react.count ??= 2;
// 		ret = () => this._$$_react.count;
// 	})();
// 	document.body.append(com);

// 	await delay();

// 	assertEquals(ret(), 2);
// });

// Deno.test(async function no_react() {
// 	const { _$, _$$ } = jsPlus;

// 	let renders = 0;
// 	const com = _$$(function () {
// 		this._$$_stale.count ??= 1;
// 		renders++;
// 		this._$$_post_render(() => {
// 			this._$$_react.count = 2;
// 			this._$$_react.count = 1;
// 		});
// 	})();
// 	document.body.append(com);

// 	await delay();

// 	assertEquals(renders, 1);
// });

// Deno.test(async function queue_renders() {
// 	const { _$, _$$ } = jsPlus;

// 	let render;
// 	let renders = 0;
// 	const com = _$$(function () {
// 		render = () => this._$$_render();
// 		renders++;
// 		this._$$_stale.count ??= 0;
// 		this._$$_post_render(() => {
// 			if (this._$$_react.count === 0) {
// 				this._$$_react.count += 1;
// 			}
// 		});
// 	})();
// 	document.body.append(com);
// 	await delay();

// 	render();
// 	render();
// 	await delay();

// 	assertEquals(renders, 4);
// });

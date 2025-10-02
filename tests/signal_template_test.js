import { assert, assertEquals } from "@std/assert";
import jsPlus, { delay } from "./setup_DOM.js";

// SIGNALS ARGUMENTS

Deno.test(async function args_simple_react() {
	const { _$$, _$ } = jsPlus;

	const ref = {};
	const com = _$$(function () {
		const text = this.signal({ init: "ciao" });
		text.set("hello");

		return _$`<p _$ref=${ref}>${sub_com(text)}</p>`;
	})();
	const sub_com = _$$(function (_text) {
		const sub_text = this.signal({ fun: (x) => x }, 0);
		return _$`${sub_text}`;
	});

	document.body.append(com);
	await delay();

	// check that the text has changed but the node is intact
	assertEquals(ref.get.textContent, "hello");
});

// STYLE

Deno.test(async function signal_style() {
	const { _$$, _$ } = jsPlus;

	let signal;
	const ref = {};
	const com = _$$(function () {
		signal = this.signal({ init: ({ display: "none" }) });
		return _$`<p _$ref=${ref} _$style=${signal}>ciao</p>`;
	})();

	document.body.append(com);
	await delay();

	signal.set({ display: "block" });
	await delay();

	assertEquals(ref.get.style.display, "block");
});

// ATTRIBUTES

Deno.test(async function signal_class_attribute() {
	const { _$$, _$ } = jsPlus;

	let signal;
	const ref = {};
	const com = _$$(function () {
		signal = this.signal({ init: "test" });
		return _$`<p _$ref=${ref} _$a-class=${signal}>ciao</p>`;
	})();

	document.body.append(com);
	await delay();

	signal.set("test2");
	await delay();

	assertEquals(ref.get.className, "test2");
});

Deno.test(async function signal_id_attribute() {
	const { _$$, _$ } = jsPlus;

	let signal;
	const com = _$$(function () {
		signal = this.signal({ init: "test" });
		return _$`<p _$a-id=${signal}>ciao</p>`;
	})();

	document.body.append(com);
	await delay();

	signal.set("test2");
	await delay();

	assertEquals(document.querySelector("#test2").textContent, "ciao");
});

Deno.test(async function signal_custom_attribute() {
	const { _$$, _$ } = jsPlus;

	let signal;
	const ref = {};
	const com = _$$(function () {
		signal = this.signal({ init: "test" });
		return _$`<p _$ref=${ref} _$a-lol=${signal}>ciao</p>`;
	})();

	document.body.append(com);
	await delay();

	signal.set("test2");
	await delay();

	assertEquals(ref.get.getAttribute("lol"), "test2");
});

// RECOMPUTE SECTION

Deno.test(async function signal_recompute() {
	const { _$$, _$ } = jsPlus;

	let signal;
	const ref = {};
	const com = _$$(function () {
		signal = this.signal({ init: _$`<p>test</p>` });
		return _$`<div _$ref=${ref}>${signal}</div>`;
	})();

	document.body.append(com);
	await delay();

	const text_node = ref.get.childNodes[1];
	assertEquals(text_node.tagName, "P");

	signal.set(_$`<img />`);
	await delay();

	const img_node = ref.get.childNodes[1];
	assertEquals(img_node.tagName, "IMG");
});

// CRASH BLOCK PROPAGATINO

Deno.test(async function block_propagation() {
	const { _$$, _$ } = jsPlus;

	let runs = 0;
	let failed = false;
	const com = _$$(function () {
		this.shared._$$_on_fail = () => (failed = true);

		const parent = this.signal({ init: 0 });
		const child_1 = this.signal({ fun: (c) => ++c }, parent);
		const child_2 = this.signal({
			fun: (c) => {
				if (c === 1) throw new Error("dead");
				return ++c;
			},
		}, parent);
		this.signal({ fun: () => ++runs }, child_1, child_2);

		// schedule one more run, it should never run cause it crashes!
		parent.set(1);
	})();

	document.body.append(com);

	await delay();

	assertEquals(runs, 1);
	assert(failed);
});

Deno.test(async function block_propagation_another_sig() {
	const { _$$, _$ } = jsPlus;

	let runs = 0;
	const com = _$$(function () {
		const parent = this.signal({
			fun: (c) => {
				if (c === 2) throw new Error("failed");
				runs++;
				return c + 1;
			},
			init: 0,
		});
		// runs once, c=1 runs=1
		parent.set();
		// runs again, c=2 and runs=2
		parent.set();
		// runs again, crash
		parent.set();
		// never runs!
	})();

	document.body.append(com);

	await delay();

	assertEquals(runs, 2);
});

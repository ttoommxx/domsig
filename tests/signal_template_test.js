import { assertEquals } from "@std/assert";
import jsPlus, { delay } from "./setup_DOM.js";

// SIGNALS ARGUMENTS

Deno.test(async function args_simple_react() {
	const { _$$, _$ } = jsPlus;

	const ref = {};
	const com = _$$(function () {
		const text = this.signal({ fun: () => "ciao" });
		text.set(() => "hello");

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
		signal = this.signal({ fun: () => ({ display: "none" }) });
		return _$`<p _$ref=${ref} _$style=${signal}>ciao</p>`;
	})();

	document.body.append(com);
	await delay();

	signal.set(() => ({ display: "block" }));
	await delay();

	assertEquals(ref.get.style.display, "block");
});

// ATTRIBUTES

Deno.test(async function signal_class_attribute() {
	const { _$$, _$ } = jsPlus;

	let signal;
	const ref = {};
	const com = _$$(function () {
		signal = this.signal({ fun: () => "test" });
		return _$`<p _$ref=${ref} _$a-class=${signal}>ciao</p>`;
	})();

	document.body.append(com);
	await delay();

	signal.set(() => "test2");
	await delay();

	assertEquals(ref.get.className, "test2");
});

Deno.test(async function signal_id_attribute() {
	const { _$$, _$ } = jsPlus;

	let signal;
	const com = _$$(function () {
		signal = this.signal({ fun: () => "test" });
		return _$`<p _$a-id=${signal}>ciao</p>`;
	})();

	document.body.append(com);
	await delay();

	signal.set(() => "test2");
	await delay();

	assertEquals(document.querySelector("#test2").textContent, "ciao");
});

Deno.test(async function signal_custom_attribute() {
	const { _$$, _$ } = jsPlus;

	let signal;
	const ref = {};
	const com = _$$(function () {
		signal = this.signal({ fun: () => "test" });
		return _$`<p _$ref=${ref} _$a-lol=${signal}>ciao</p>`;
	})();

	document.body.append(com);
	await delay();

	signal.set(() => "test2");
	await delay();

	assertEquals(ref.get.getAttribute("lol"), "test2");
});

// RECOMPUTE SECTION

Deno.test(async function signal_recompute() {
	const { _$$, _$ } = jsPlus;

	let signal;
	const ref = {};
	const com = _$$(function () {
		signal = this.signal({ fun: () => _$`<p>test</p>` });
		return _$`<div _$ref=${ref}>${signal}</div>`;
	})();

	document.body.append(com);
	await delay();

	const text_node = ref.get.childNodes[1];
	assertEquals(text_node.tagName, "P");

	signal.set(() => _$`<img />`);
	await delay();

	const img_node = ref.get.childNodes[1];
	assertEquals(img_node.tagName, "IMG");
});

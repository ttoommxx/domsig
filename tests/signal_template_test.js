import { assertEquals } from "@std/assert";
import jsPlus, { delay } from "./setup_DOM.js";

// TODO: for the templating (each one of them)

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
	await delay(0);

	// check that the text has changed but the node is intact
	assertEquals(ref.get.textContent, "hello");
});

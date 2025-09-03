import { assert, assertEquals, assertNotEquals } from "jsr:@std/assert";
import itd, { delay } from "./setup_DOM.js";

// TODO:
// async post render
// async cleanup
// _$$_find_shared
// _$$_render_step
// _$$_stale
// _$$_react
// _$$_shared
// _$$_component
// and life cycle

// RENDERING

itd(async function render({ _$$, _$ }) {
	let render;
	const com = _$$(function () {
		render = this._$$_render;
		return _$`<p>ciao</p>`;
	})();
	document.body.append(com);
	await delay();

	// take the current p
	const pre_node = document.querySelector("p");
	assert(pre_node);

	// render
	render();
	await delay();

	// check that the node has changed
	const post_node = document.querySelector("p");
	assert(post_node);

	// check that the render happened and the two nodes are different
	assertNotEquals(pre_node, post_node);
});

itd(async function post_render({ _$$, _$ }) {
	let post_render = false;
	const com = _$$(function () {
		this._$$_post_render(() => {
			post_render = true;
		});
		return _$`<p>ciao</p>`;
	})();
	document.body.append(com);
	await delay();

	assert(post_render);
});

itd(async function multi_ordered_post_render({ _$$, _$ }) {
	let post_render = 0;
	const com = _$$(function () {
		this._$$_post_render(() => {
			if (post_render == 0) {
				post_render = 1;
			}
		});
		this._$$_post_render(() => {
			if (post_render == 1) {
				post_render = 2;
			}
		});
		return _$`<p>ciao</p>`;
	})();
	document.body.append(com);
	await delay();

	assertEquals(post_render, 2);
});

itd(async function cleanup({ _$$, _$ }) {
	let cleaned = false;
	let render;
	const com = _$$(function () {
		render = this._$$_render;
		this._$$_post_render(() => () => cleaned = true);
		return _$`<p>ciao</p>`;
	})();
	document.body.append(com);
	await delay();

	render();
	await delay();

	assert(cleaned);
});

itd(async function multi_cleanup({ _$$, _$ }) {
	let cleaned = 0;
	let render;
	const com = _$$(function () {
		render = this._$$_render;
		this._$$_post_render(() => () => {
			if (cleaned == 1) {
				cleaned = 2;
			}
		});
		this._$$_post_render(() => () => {
			if (cleaned == 0) {
				cleaned = 1;
			}
		});
		return _$`<p>ciao</p>`;
	})();
	document.body.append(com);
	await delay();

	render();
	await delay();

	assertEquals(cleaned, 2);
});

// ASYNC RENDER

// TODO: set up two POST RENDERS WITH DELAY, and do some vague check with the timing maybe?
// itd(async function multi_ordered_post_render({ _$$, _$ }) {
// 	let post_render = 0;
// 	const com = _$$(function () {
// 		this._$$_post_render(() => {
// 			if (post_render == 0) {
// 				post_render = 1;
// 			}
// 		});
// 		this._$$_post_render(() => {
// 			if (post_render == 1) {
// 				post_render = 2;
// 			}
// 		});
// 		return _$`<p>ciao</p>`;
// 	})();
// 	document.body.append(com);
// 	await delay();

// 	assertEquals(post_render, 2);
// });

import { assert, assertEquals, assertNotEquals } from "jsr:@std/assert";
import itd, { async_jump, delay } from "./setup_DOM.js";

// RENDERING

itd(async function render({ _$$, _$ }) {
	let render;
	const com = _$$(function () {
		render = () => this._$$_render();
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
	})();
	document.body.append(com);
	await delay();

	assertEquals(post_render, 2);
});

// CLEANUP

itd(async function cleanup({ _$$, _$ }) {
	let cleaned = false;
	let render;
	const com = _$$(function () {
		render = () => this._$$_render();
		this._$$_post_render(() => () => cleaned = true);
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
		render = () => this._$$_render();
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
	})();
	document.body.append(com);
	await delay();

	render();
	await delay();

	assertEquals(cleaned, 2);
});

itd(async function remove({ _$$, _$, _$$_remove }) {
	let cleaned = false;
	const com = _$$(function () {
		this._$$_post_render(() => () => cleaned = true);
	})();
	document.body.append(com);
	await delay();

	[...document.body.childNodes].forEach(_$$_remove);
	await delay();

	assert(cleaned);
});

// ASYNC RENDER

itd(async function post_render_delay({ _$$, _$ }) {
	let render;
	let count = 0;
	let is_count_1 = false;
	const com = _$$(function () {
		render = () => this._$$_render();
		is_count_1 = count == 1;
		this._$$_post_render(() => delay().then(() => count += 1));
	})();
	document.body.append(com);
	await delay();

	// render
	render();
	await delay();

	assert(is_count_1);
});

// just add an extra function as return of post render, same as the previous unit test
itd(async function cleanup_async({ _$$, _$ }) {
	let render;
	let count = 0;
	let is_count_1 = false;
	const com = _$$(function () {
		render = () => this._$$_render();
		is_count_1 = count == 1;
		this._$$_post_render(() => () => async_jump(5).then(() => count += 1));
	})();
	document.body.append(com);
	await delay();

	// render
	render();
	await delay();

	assert(is_count_1);
});

// FAILURES

itd(async function fail_render({ _$, _$$ }) {
	const com = _$$(function () {
		throw new Error("err");
	})();
	document.body.append(com);
	await delay();

	const nodes = [...document.body.childNodes];
	assertEquals(nodes.length, 0);
});

itd(async function fail_post_render({ _$, _$$ }) {
	const com = _$$(function () {
		this._$$_post_render(() => {
			throw new Error("err");
		});
	})();
	document.body.append(com);
	await delay();

	const nodes = [...document.body.childNodes];
	assertEquals(nodes.length, 0);
});

itd(async function fail_cleanup({ _$, _$$ }) {
	let render;
	const com = _$$(function () {
		render = () => this._$$_render();
		this._$$_post_render(() => () => {
			throw new Error("err");
		});
	})();
	document.body.append(com);
	await delay();

	render();
	await delay();

	const nodes = [...document.body.childNodes];
	assertEquals(nodes.length, 0);
});

// RENDER STEP

itd(async function render_steps({ _$, _$$ }) {
	let step_render = false;
	let step_post_render = false;
	let step_cleanup = false;

	let render;
	let ref;
	const com = _$$(function () {
		render = () => this._$$_render();
		step_render = this._$$_render_step === "render";

		this._$$_post_render(() => {
			step_post_render = this._$$_render_step === "post render";
			return () => (step_cleanup = this._$$_render_step === "cleanup");
		});

		ref = () => {
			assertEquals(this._$$_render_step, "free");
		};
	})();
	document.body.append(com);
	await delay();

	render();
	await delay();

	assert(step_render);
	assert(step_post_render);
	assert(step_cleanup);
	ref();
});

itd(async function queue_renders({ _$, _$$ }) {
	let render;
	let renders = 0;
	const com = _$$(function () {
		render = () => this._$$_render();
		renders++;
	})();
	document.body.append(com);
	await delay();

	render();
	render();
	await delay();

	assertEquals(renders, 3);
});

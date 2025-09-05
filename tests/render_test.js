import { assert, assertEquals, assertNotEquals } from "jsr:@std/assert";
import itd, { delay, floating_err } from "./setup_DOM.js";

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

itd(async function post_render_delay({ _$$, _$ }) {
	let render;
	let count = 0;
	let is_count_1 = false;
	const com = _$$(function () {
		render = this._$$_render;
		is_count_1 = count == 1;
		this._$$_post_render(() => delay().then(() => count += 1));
		return _$`<p>ciao</p>`;
	})();
	document.body.append(com);
	await delay();

	// render
	render();
	await delay(1);

	assert(is_count_1);
});

// just add an extra function as return of post render, same as the previous unit test
itd(async function cleanup_async({ _$$, _$ }) {
	let render;
	let count = 0;
	let is_count_1 = false;
	const com = _$$(function () {
		render = this._$$_render;
		is_count_1 = count == 1;
		this._$$_post_render(() => () => delay().then(() => count += 1));
		return _$`<p>ciao</p>`;
	})();
	document.body.append(com);
	await delay();

	// render
	render();
	await delay(1);

	assert(is_count_1);
});

// FAILURES

itd(async function fail_render({ _$, _$$ }) {
	await floating_err(async (get_err) => {
		const com = _$$(function () {
			throw new Error("err");
			return _$`<p>ciao</p>`;
		})();
		document.body.append(com);
		await delay();

		const msg = get_err();
		assertEquals(msg, "err");

		const node = document.body.querySelector("jsplus-component");
		assertEquals(node, null);
	});
});

// TODO: fail post render, fail cleanup + assert what should happen after the fail!!

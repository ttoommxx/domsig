import { assert, assertEquals } from "jsr:@std/assert";
import itd, { delay, floating_err } from "./setup_DOM.js";

// SHARED

itd(async function find_shared({ _$$, _$ }) {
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

itd(async function error_boundary({ _$$, _$ }) {
	await floating_err(async (get_err) => {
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
		assertEquals(get_err(), "err");
	});
});

// COMPONENT

itd(async function component({ _$$, _$ }) {
	let component;
	const com = _$$(function () {
		component = this._$$_component;
	})();
	document.body.append(com);
	await delay();

	const node = document.body.firstChild;
	assertEquals(node, component);
});

// STALE

itd(async function stale_state({ _$$, _$ }) {
	let render;
	let count;
	const com = _$$(function () {
		render = this._$$_render;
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

itd(async function react_stale({ _$$, _$ }) {
	let count;
	const com = _$$(function () {
		this._$$_stale.count ??= 1;
		count = this._$$_stale.count;
		this._$$_post_render(() => {
			if (count == 1) {
				this._$$_react.count++;
			}
		});
	})();
	document.body.append(com);

	await delay();

	assertEquals(count, 2);
});

itd(async function define_react({ _$$, _$ }) {
	let ret;
	const com = _$$(function () {
		this._$$_react.count ??= 2;
		ret = () => this._$$_react.count;
	})();
	document.body.append(com);

	await delay();

	assertEquals(ret(), 2);
});

itd(async function no_react({ _$$, _$ }) {
	let renders = 0;
	const com = _$$(function () {
		this._$$_stale.count ??= 1;
		renders++;
		this._$$_post_render(() => {
			this._$$_react.count = 2;
			this._$$_react.count = 1;
		});
	})();
	document.body.append(com);

	await delay();

	assertEquals(renders, 1);
});

itd(async function queue_renders({ _$, _$$ }) {
	let render;
	let renders = 0;
	const com = _$$(function () {
		render = this._$$_render;
		renders++;
		this._$$_stale.count ??= 0;
		this._$$_post_render(() => {
			if (this._$$_react.count === 0) {
				this._$$_react.count += 1;
			}
		});
	})();
	document.body.append(com);
	await delay();

	render();
	render();
	await delay();

	assertEquals(renders, 4);
});

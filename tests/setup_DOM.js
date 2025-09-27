import { NodeFilter, parseHTML } from "linkedom";

// MOCK THE GLOBALS

/**
 * @typedef {import("../jsPlus/jsPlus.js")} jsPlus
 */

/**
 * @type {{
 * 		_$: jsPlus["_$"],
 * 		_$$: jsPlus["_$$"],
 * 		router: jsPlus["router"]
 * }}
 */
let jsPlus = {};
let _PREV_GLOB = null;

// DOM SETUP

Deno.test.beforeAll(async function setupGlobals() {
	if (_PREV_GLOB) {
		throw new Error("Globals already set!");
	}

	_PREV_GLOB = {
		window: globalThis.window,
		document: globalThis.doument,
		customElements: globalThis.customlements,
		HTMLElement: globalThis.HTMLElement,
		Node: globalThis.Node,
		NodeFilter: globalThis.NodeFilter,
	};

	const {
		window,
		document,
		customElements,
		HTMLElement,
		Node,
	} = parseHTML(`<!doctype html><html><head></head><body></body></html>`);

	globalThis.window = window;
	globalThis.document = document;
	globalThis.customElements = customElements;
	globalThis.HTMLElement = HTMLElement;
	globalThis.Node = Node;
	globalThis.NodeFilter = NodeFilter;

	const module = await import("../jsPlus/jsPlus.js");
	Object.assign(jsPlus, module);
});

Deno.test.afterEach(function () {
	document.head.replaceChildren();
	document.body.replaceChildren();
});

Deno.test.afterAll(function restoreGlobals() {
	Object.assign(globalThis, _PREV_GLOB);

	_PREV_GLOB = null;
	jsPlus = {};
});

// exports and utils

export function async_jump(n = 1) {
	let res = Promise.resolve();
	for (let i = 1; i < n; i++) {
		res = res.then();
	}
	return res;
}

export function delay(ms = 0) {
	return new Promise((resolve) => setTimeout(resolve, ms));
}

export function get_random_string(n) {
	const alpha = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
	let res = "";
	for (let i = 0; i < n; i++) {
		const idx = Math.floor(Math.random() * alpha.length);
		res += alpha.charAt(idx);
	}
	return res;
}

// export async function floating_err(fun) {
// 	let message = null;
// 	const handler = (event) => {
// 		message = event.reason.message;
// 		event.preventDefault();
// 	};

// 	try {
// 		globalThis.addEventListener("unhandledrejection", handler);
// 		await fun(() => message);
// 	} finally {
// 		globalThis.removeEventListener("unhandledrejection", handler);
// 	}
// }

export default jsPlus;

import { parseHTML } from "npm:linkedom";
import {
	afterAll,
	afterEach,
	beforeAll,
	beforeEach,
	it,
} from "jsr:@std/testing/bdd";

// MOCK THE GLOBALS

let jsPlus = null;
let _PREV_GLOB = null;

// DOM SETUP

beforeAll(async function setupGlobals() {
	if (_PREV_GLOB) {
		throw new Error("Globals already set!");
	}

	_PREV_GLOB = {
		window: globalThis.window,
		document: globalThis.doument,
		customElements: globalThis.customlements,
		HTMLElement: globalThis.HTMLElement,
		Node: globalThis.Node,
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

	jsPlus = await import("../jsPlus.js");
});

beforeEach(function () {
	// so that can access jsPlus via this keyword
	Object.assign(this, jsPlus);
});

afterEach(function () {
	document.head.replaceChildren();
	document.body.replaceChildren();
	jsPlus._$.templates = [];
});

afterAll(function restoreGlobals() {
	Object.assign(globalThis, _PREV_GLOB);

	_PREV_GLOB = null;
	jsPlus = null;
});

// exports and utils

function noop() {}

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

export default function itd(fun) {
	const wrap = Object.defineProperty(
		function () {
			return fun(this);
		},
		"name",
		{ value: fun.name },
	);
	it(wrap);
}

export async function floating_err(fun) {
	let message = null;
	const handler = (event) => {
		message = event.reason.message;
		event.preventDefault();
	};

	const old_debug = console.debug;
	console.debug = noop;
	globalThis.addEventListener("unhandledrejection", handler);

	try {
		await fun(() => message);
	} finally {
		console.debug = old_debug;
		globalThis.removeEventListener("unhandledrejection", handler);
	}
}

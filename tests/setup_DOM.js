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

export default function test(test) {
	const wrap = Object.defineProperty(
		function () {
			test(this);
		},
		"name",
		{ value: test.name },
	);
	it(wrap);
}

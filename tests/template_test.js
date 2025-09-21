import jsPlus from "./setup_DOM.js";
import { assert, assertEquals } from "@std/assert";

// HTML TEMPLATING

Deno.test(function node() {
	const { _$ } = jsPlus;

	const frag = _$`<p>text</p>`;
	const p = [...frag.childNodes][0];
	assertEquals(p.textContent, "text");
});

Deno.test(function nest_node() {
	const { _$ } = jsPlus;

	const frag = _$`<div><p>text</p></div>`.querySelector("p");
	assertEquals(frag.textContent, "text");
});

Deno.test(function list_nodes() {
	const { _$ } = jsPlus;

	const frag = _$`<div>node1</div><p>node2</p>`;
	// remember, it's a fragment
	const nodes = [...frag.childNodes].map((n) => n.tagName);
	assertEquals(nodes, ["DIV", "P"]);
});

// PASSING NODES

Deno.test(function add_node_solo() {
	const { _$ } = jsPlus;

	const node = document.createElement("div");
	const frag = _$`${node}`;
	const nodes = [...frag.childNodes];
	assertEquals(nodes, [node]);
});

Deno.test(function add_node_flat() {
	const { _$ } = jsPlus;

	const node = document.createElement("div");
	const frag = _$`${node}<p>text</p>`;
	// there might be text nodes, filter them out
	const nodes = [...frag.childNodes];
	assertEquals(nodes[0], node);
});

Deno.test(function add_node_nested() {
	const { _$ } = jsPlus;

	const node = document.createElement("p");
	const frag = _$`<div>${node}</div>`;
	const div = [...frag.childNodes][0];
	assertEquals(div.firstChild, node);
});

// PASSING CSS

Deno.test(function css_single() {
	const { _$ } = jsPlus;

	const frag = _$`<div _$a-style=${{
		display: "none",
		visibility: "hidden",
	}}></div>`;
	const div = [...frag.childNodes][0];
	assertEquals(div.style.display, "none");
	assertEquals(div.style.visibility, "hidden");
});

Deno.test(function css_empty() {
	const { _$ } = jsPlus;

	const frag = _$`<div _$a-style=${{}}></div>`;
	const div = [...frag.childNodes][0];
	assertEquals(div.style.length, 0);
});

Deno.test(function css_spaces() {
	const { _$ } = jsPlus;

	const frag = _$`<div _$a-style   = ${{ display: "none" }}></div>`;
	const div = [...frag.childNodes][0];
	assertEquals(div.style.display, "none");
});

// PASSING ATTRIBUTES

Deno.test(function attribute_single() {
	const { _$ } = jsPlus;

	const frag = _$`<div _$a-class=${55}></div>`;
	const div = [...frag.childNodes][0];
	assertEquals(div.className, "55");
});

Deno.test(function attribute_empty() {
	const { _$ } = jsPlus;

	const frag = _$`<div _$a-rest=${""}></div>`;
	const div = [...frag.childNodes][0];
	assertEquals(div.getAttribute("rest"), null);
});

Deno.test(function attribute_space() {
	const { _$ } = jsPlus;

	const frag = _$`<div _$a-custom   = ${"works"}></div>`;
	const div = [...frag.childNodes][0];
	assertEquals(div.getAttribute("custom"), "works");
});

// PASSING EVENTS

Deno.test(function event_single() {
	const { _$ } = jsPlus;

	let is_clicked = false;
	const frag = _$`<div _$on=${{ click: () => is_clicked = true }}></div>`;
	const node = [...frag.childNodes][0];
	node.click();
	assert(is_clicked);
});

Deno.test(function event_multi() {
	const { _$ } = jsPlus;

	let ev = 0;
	const events = { click: () => ev++, focus: () => ev++ };
	const frag = _$`<form _$on=${events}></form>`;
	const node = [...frag.childNodes][0];
	node.click();
	node.focus();
	assertEquals(ev, 2);
});

Deno.test(function event_spaces() {
	const { _$ } = jsPlus;

	let is_clicked = false;
	const frag = _$`<div _$on   =  ${{
		click: () => is_clicked = true,
	}}></div>`;
	const node = [...frag.childNodes][0];
	node.click();
	assert(is_clicked);
});

// PASSING REFERENCE

Deno.test(function ref() {
	const { _$ } = jsPlus;

	const ref = {};
	_$`<div _$ref=${ref}></div>`;
	assertEquals(ref.get.tagName, "DIV");
});

Deno.test(function ref_spaces() {
	const { _$ } = jsPlus;

	const ref = {};
	_$`<div _$ref  =   ${ref}></div>`;
	assertEquals(ref.get.tagName, "DIV");
});

// PASSING PROMISES

Deno.test(async function promise_simple() {
	const { _$ } = jsPlus;

	const p = Promise.resolve("ciao");
	const frag = _$`${p}`;
	document.body.append(frag);
	await p;
	const node = [...document.body.childNodes][0];
	assertEquals(node.textContent, "ciao");
});

Deno.test(async function promise_template() {
	const { _$ } = jsPlus;

	const p = Promise.resolve(["<p>ciao</p>", "<div>hello</div>"]);
	const frag = _$`${p}`;
	document.body.append(frag);
	await p;
	const nodes = [...document.body.childNodes].map((n) => n.tagName);
	assertEquals(nodes, ["P", "DIV"]);
});

Deno.test(async function promise_node() {
	const { _$ } = jsPlus;

	const p = Promise.resolve(document.createElement("p"));
	const frag = _$`${p}`;
	document.body.append(frag);
	await p;
	const node = [...document.body.childNodes].map((n) => n.tagName);
	assertEquals(node, ["P"]);
});

Deno.test(async function promise_fail() {
	const { _$ } = jsPlus;

	const p = Promise.reject();
	const frag = _$`${p}`;
	document.body.append(frag);
	await Promise.resolve();
	const nodes = [...document.body.childNodes];
	assertEquals(nodes.length, 0);
});

// TEMPLATING

Deno.test(function to_string() {
	const { _$ } = jsPlus;

	const obj = { toString: () => "ciao" };

	const frag = _$`<p>${obj}</p>`;
	const node = [...frag.childNodes][0];
	assertEquals(node.textContent, "ciao");
});

Deno.test(function custom_template() {
	const { _$ } = jsPlus;

	class test {
		is(_value, prev_t) {
			return prev_t.endsWith("foo");
		}
		read(value) {
			return value + 1;
		}
		write() {}
	}
	_$.templates.push(test);

	const frag = _$`<p>foo${1}</p>`;
	const node = [...frag.childNodes][0];
	assertEquals(node.textContent, "foo2");
});

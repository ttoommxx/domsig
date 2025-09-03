import "./setup_DOM.js";
import { it } from "jsr:@std/testing/bdd";
import { assert, assertEquals } from "jsr:@std/assert";

// HTML TEMPLATING

it(function node() {
	const { _$ } = this;

	const frag = _$`<p>text</p>`;
	const p = [...frag.childNodes][0];
	assertEquals(p.textContent, "text");
});

it(function nest_node() {
	const { _$ } = this;

	const frag = _$`<div><p>text</p></div>`.querySelector("p");
	assertEquals(frag.textContent, "text");
});

it(function list_nodes() {
	const { _$ } = this;

	const frag = _$`<div>node1</div><p>node2</p>`;
	// remember, it's a fragment
	const nodes = [...frag.childNodes].map((n) => n.tagName);
	assertEquals(nodes, ["DIV", "P"]);
});

// PASSING NODES

it(function add_node_solo() {
	const { _$ } = this;

	const node = document.createElement("div");
	const frag = _$`${node}`;
	const nodes = [...frag.childNodes];
	assertEquals(nodes, [node]);
});

it(function add_node_flat() {
	const { _$ } = this;

	const node = document.createElement("div");
	const frag = _$`${node}<p>text</p>`;
	// there might be text nodes, filter them out
	const nodes = [...frag.childNodes];
	assertEquals(nodes[0], node);
});

it(function add_node_nested() {
	const { _$ } = this;

	const node = document.createElement("p");
	const frag = _$`<div>${node}</div>`;
	const div = [...frag.childNodes][0];
	assertEquals(div.firstChild, node);
});

// PASSING CSS

it(function css_single() {
	const { _$ } = this;

	const frag = _$`<div _$css=${{
		display: "none",
		visibility: "hidden",
	}}></div>`;
	const div = [...frag.childNodes][0];
	assertEquals(div.style.display, "none");
	assertEquals(div.style.visibility, "hidden");
});

it(function css_empty() {
	const { _$ } = this;

	const frag = _$`<div _$css=${{}}></div>`;
	const div = [...frag.childNodes][0];
	assertEquals(div.style.length, 0);
});

it(function css_spaces() {
	const { _$ } = this;

	const frag = _$`<div _$css   = ${{ display: "none" }}></div>`;
	const div = [...frag.childNodes][0];
	assertEquals(div.style.display, "none");
});

// PASSING EVENTS

it(function event_single() {
	const { _$ } = this;

	let is_clicked = false;
	const frag = _$`<div _$on=${{ click: () => is_clicked = true }}></div>`;
	const node = [...frag.childNodes][0];
	node.click();
	assert(is_clicked);
});

it(function event_multi() {
	const { _$ } = this;

	let ev = 0;
	const events = { click: () => ev++, focus: () => ev++ };
	const frag = _$`<form _$on=${events}></form>`;
	const node = [...frag.childNodes][0];
	node.click();
	node.focus();
	assertEquals(ev, 2);
});

it(function event_spaces() {
	const { _$ } = this;

	let is_clicked = false;
	const frag = _$`<div _$on   =  ${{
		click: () => is_clicked = true,
	}}></div>`;
	const node = [...frag.childNodes][0];
	node.click();
	assert(is_clicked);
});

// PASSING REFERENCE

it(function ref() {
	const { _$ } = this;

	const ref = {};
	_$`<div _$ref=${ref}></div>`;
	assertEquals(ref.get.tagName, "DIV");
});

it(function ref_spaces() {
	const { _$ } = this;

	const ref = {};
	_$`<div _$ref  =   ${ref}></div>`;
	assertEquals(ref.get.tagName, "DIV");
});

// PASSING PROMISES

it(async function promise_simple() {
	const { _$ } = this;

	const p = Promise.resolve("ciao");
	const frag = _$`${p}`;
	document.body.append(frag);
	await p;
	const node = [...document.body.childNodes][0];
	assertEquals(node.textContent, "ciao");
});

it(async function promise_template() {
	const { _$ } = this;

	const p = Promise.resolve(["<p>ciao</p>", "<div>hello</div>"]);
	const frag = _$`${p}`;
	document.body.append(frag);
	await p;
	const nodes = [...document.body.childNodes].map((n) => n.tagName);
	assertEquals(nodes, ["P", "DIV"]);
});

it(async function promise_node() {
	const { _$ } = this;

	const p = Promise.resolve(document.createElement("p"));
	const frag = _$`${p}`;
	document.body.append(frag);
	await p;
	const node = [...document.body.childNodes].map((n) => n.tagName);
	assertEquals(node, ["P"]);
});

it(async function promise_fail() {
	const { _$ } = this;

	const p = Promise.reject();
	const frag = _$`${p}`;
	document.body.append(frag);
	await Promise.resolve();
	const nodes = [...document.body.childNodes];
	assertEquals(nodes.length, 0);
});

// TEMPLATING

it(function to_string() {
	const { _$ } = this;

	const obj = { toString: () => "ciao" };

	const frag = _$`<p>${obj}</p>`;
	const node = [...frag.childNodes][0];
	assertEquals(node.textContent, "ciao");
});

it(function custom_template() {
	const { _$ } = this;

	class test {
		is(value, prev_t) {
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

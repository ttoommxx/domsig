import test from "./setup_DOM.js";
import { assert, assertEquals } from "jsr:@std/assert";

// HTML TEMPLATING

test(function node({ _$ }) {
	const frag = _$`<p>text</p>`;
	const p = [...frag.childNodes][0];
	assertEquals(p.textContent, "text");
});

test(function nest_node({ _$ }) {
	const frag = _$`<div><p>text</p></div>`.querySelector("p");
	assertEquals(frag.textContent, "text");
});

test(function list_nodes({ _$ }) {
	const frag = _$`<div>node1</div><p>node2</p>`;
	// remember, it's a fragment
	const nodes = [...frag.childNodes].map((n) => n.tagName);
	assertEquals(nodes, ["DIV", "P"]);
});

// PASSING NODES

test(function add_node_solo({ _$ }) {
	const node = document.createElement("div");
	const frag = _$`${node}`;
	const nodes = [...frag.childNodes];
	assertEquals(nodes, [node]);
});

test(function add_node_flat({ _$ }) {
	const node = document.createElement("div");
	const frag = _$`${node}<p>text</p>`;
	// there might be text nodes, filter them out
	const nodes = [...frag.childNodes];
	assertEquals(nodes[0], node);
});

test(function add_node_nested({ _$ }) {
	const node = document.createElement("p");
	const frag = _$`<div>${node}</div>`;
	const div = [...frag.childNodes][0];
	assertEquals(div.firstChild, node);
});

// PASSING CSS

test(function css_single({ _$ }) {
	const frag = _$`<div _$css=${{
		display: "none",
		visibility: "hidden",
	}}></div>`;
	const div = [...frag.childNodes][0];
	assertEquals(div.style.display, "none");
	assertEquals(div.style.visibility, "hidden");
});

test(function css_empty({ _$ }) {
	const frag = _$`<div _$css=${{}}></div>`;
	const div = [...frag.childNodes][0];
	assertEquals(div.style.length, 0);
});

test(function css_spaces({ _$ }) {
	const frag = _$`<div _$css   = ${{ display: "none" }}></div>`;
	const div = [...frag.childNodes][0];
	assertEquals(div.style.display, "none");
});

// PASSING EVENTS

test(function event_single({ _$ }) {
	let is_clicked = false;
	const frag = _$`<div _$on=${{ click: () => is_clicked = true }}></div>`;
	const node = [...frag.childNodes][0];
	node.click();
	assert(is_clicked);
});

test(function event_multi({ _$ }) {
	let ev = 0;
	const events = { click: () => ev++, focus: () => ev++ };
	const frag = _$`<form _$on=${events}></form>`;
	const node = [...frag.childNodes][0];
	node.click();
	node.focus();
	assertEquals(ev, 2);
});

test(function event_spaces({ _$ }) {
	let is_clicked = false;
	const frag = _$`<div _$on   =  ${{
		click: () => is_clicked = true,
	}}></div>`;
	const node = [...frag.childNodes][0];
	node.click();
	assert(is_clicked);
});

// PASSING REFERENCE

test(function ref({ _$ }) {
	const ref = {};
	_$`<div _$ref=${ref}></div>`;
	assertEquals(ref.get.tagName, "DIV");
});

test(function ref_spaces({ _$ }) {
	const ref = {};
	_$`<div _$ref  =   ${ref}></div>`;
	assertEquals(ref.get.tagName, "DIV");
});

// PASSING PROMISES

test(async function promise_simple({ _$ }) {
	const p = Promise.resolve("ciao");
	const frag = _$`${p}`;
	document.body.append(frag);
	await p;
	const node = [...document.body.childNodes][0];
	assertEquals(node.textContent, "ciao");
});

test(async function promise_template({ _$ }) {
	const p = Promise.resolve(["<p>ciao</p>", "<div>hello</div>"]);
	const frag = _$`${p}`;
	document.body.append(frag);
	await p;
	const nodes = [...document.body.childNodes].map((n) => n.tagName);
	assertEquals(nodes, ["P", "DIV"]);
});

test(async function promise_node({ _$ }) {
	const p = Promise.resolve(document.createElement("p"));
	const frag = _$`${p}`;
	document.body.append(frag);
	await p;
	const node = [...document.body.childNodes].map((n) => n.tagName);
	assertEquals(node, ["P"]);
});

test(async function promise_fail({ _$ }) {
	const p = Promise.reject();
	const frag = _$`${p}`;
	document.body.append(frag);
	await Promise.resolve();
	const nodes = [...document.body.childNodes];
	assertEquals(nodes.length, 0);
});

// TEMPLATING

test(function to_string({ _$ }) {
	const obj = { toString: () => "ciao" };

	const frag = _$`<p>${obj}</p>`;
	const node = [...frag.childNodes][0];
	assertEquals(node.textContent, "ciao");
});

test(function custom_template({ _$ }) {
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

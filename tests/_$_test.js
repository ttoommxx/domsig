import "./setup_DOM.js";
import { assert, assertEquals } from "jsr:@std/assert";

const { _$ } = await import("../jsPlus.js");

// HTML TEMPLATING

Deno.test(function node() {
    const frag = _$`<p>text</p>`;
    const p = [...frag.childNodes][0];
    assertEquals(p.textContent, "text");
});

Deno.test(function nest_node() {
    const frag = _$`<div><p>text</p></div>`.querySelector("p");
    assertEquals(frag.textContent, "text");
});

Deno.test(function list_nodes() {
    const frag = _$`<div>node1</div><p>node2</p>`;
    // remember, it's a fragment
    const nodes = [...frag.childNodes].map((n) => n.tagName);
    assertEquals(nodes, ["DIV", "P"]);
});

// PASSING NODES

Deno.test(function add_node_solo() {
    const node = document.createElement("div");
    const frag = _$`${node}`;
    const nodes = [...frag.childNodes];
    assertEquals(nodes, [node]);
});

Deno.test(function add_node_flat() {
    const node = document.createElement("div");
    const frag = _$`${node}<p>text</p>`;
    // there might be text nodes, filter them out
    const nodes = [...frag.childNodes];
    assertEquals(nodes[0], node);
});

Deno.test(function add_node_nested() {
    const node = document.createElement("p");
    const frag = _$`<div>${node}</div>`;
    const div = [...frag.childNodes][0];
    assertEquals(div.firstChild, node);
});

// PASSING CSS

Deno.test(function css_single() {
    const frag = _$`<div _$css=${{
        display: "none",
        visibility: "hidden",
    }}></div>`;
    const div = [...frag.childNodes][0];
    assertEquals(div.style.display, "none");
    assertEquals(div.style.visibility, "hidden");
});

Deno.test(function css_empty() {
    const frag = _$`<div _$css=${{}}></div>`;
    const div = [...frag.childNodes][0];
    assertEquals(div.style.length, 0);
});

Deno.test(function css_spaces() {
    const frag = _$`<div _$css   = ${{ display: "none" }}></div>`;
    const div = [...frag.childNodes][0];
    assertEquals(div.style.display, "none");
});

// PASSING EVENTS

Deno.test(function event_single() {
    let is_clicked = false;
    const frag = _$`<div _$on=${{ click: () => is_clicked = true }}></div>`;
    const node = [...frag.childNodes][0];
    node.click();
    assert(is_clicked);
});

Deno.test(function event_multi() {
    let ev = 0;
    const events = { click: () => ev++, focus: () => ev++ };
    const frag = _$`<form _$on=${events}></form>`;
    const node = [...frag.childNodes][0];
    node.click();
    node.focus();
    assertEquals(ev, 2);
});

Deno.test(function event_spaces() {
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
    const ref = {};
    _$`<div _$ref=${ref}></div>`;
    assertEquals(ref.get.tagName, "DIV");
});

Deno.test(function ref_spaces() {
    const ref = {};
    _$`<div _$ref  =   ${ref}></div>`;
    assertEquals(ref.get.tagName, "DIV");
});

// PASSING PROMISES

Deno.test(async function promise_simple() {
    const p = Promise.resolve("ciao");
    const frag = _$`${p}`;
    document.body.append(frag);
    await p;
    const node = [...document.body.childNodes][0];
    assertEquals(node.textContent, "ciao");
});

// Deno.test(async function promise_template() {
//     const p = Promise.resolve(["<p>ciao</p>", "<div>hello</div>"]);
//     const frag = _$`${p}`;
//     document.body.append(frag);
//     await p;
//     const node = document.querySelector("p");
//     assertEquals(node.textContent, "ciao");
// });

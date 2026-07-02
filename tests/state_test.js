import { assert, assertEquals } from "@std/assert";
import jsPlus, { delay, get_random_string } from "./setup_DOM.js";

// SHARED

Deno.test(async function find_shared() {
  const { _$, _$$ } = jsPlus;

  const sym = Symbol();
  let success = false;
  const sub_com = _$$(function () {
    this.findShared(sym)();
  })();
  const com = _$$(function () {
    this.shared[sym] = () => (success = true);
    return _$`<div>${sub_com}</div>`;
  })();
  document.body.append(com);
  await delay();

  assert(success);
});

// below is like this:
// true => {false, * => origin, false}
Deno.test(async function find_shared_complex() {
  const { _$, _$$ } = jsPlus;

  const sym = Symbol();
  let success = false;
  const sub_com_1 = _$$(function () {
    this.shared[sym] = () => (success = false);
  })();
  const sub_com_2 = _$$(function () {
    // fake shared state, with string rather than symbol
    this.shared["sym"] = () => (success = false);
    return _$`<div>${sub_sub_com}</div>`;
  })();
  const sub_sub_com = _$$(function () {
    this.findShared(sym)();
  })();
  const sub_com_3 = _$$(function () {
    this.shared[sym] = () => (success = false);
  })();

  const com = _$$(function () {
    this.shared[sym] = () => (success = true);
    return _$`<div>${sub_com_1}${sub_com_2}${sub_com_3}</div>`;
  })();
  document.body.append(com);
  await delay();

  assert(success);
});

Deno.test(async function error_boundary() {
  const { _$, _$$ } = jsPlus;

  let err;
  const sub_com = _$$(function () {
    throw new Error("hello");
  });
  const com = _$$(function () {
    this.shared._$$_on_fail = (e) => {
      err = e.message;
    };
    return _$`<div>${sub_com()}</div>`;
  })();
  document.body.append(com);
  await delay();

  assertEquals(err, "hello");
});

Deno.test(async function element_attributes() {
  const { _$, _$$ } = jsPlus;

  const com_std = _$$(function () {})();
  document.body.append(com_std);
  await delay();

  const [node_std] = document.body.childNodes;
  assertEquals(node_std.style.display, "contents");
  // assertEquals(node_std.style.getPropertyPriority("display"), "important"); TODO: missing
});

Deno.test(async function name_component() {
  const { _$, _$$ } = jsPlus;

  // create a function with a random name
  const name = get_random_string(10).toUpperCase();
  const fun = Object.defineProperty(function () {}, "name", { value: name });

  const com_std = _$$(fun)();
  document.body.append(com_std);
  await delay();

  const [node_std] = document.body.childNodes;
  assert(node_std.tagName.startsWith(`JSPLUS-${name}`));
});

import { parseHTML } from "npm:linkedom";

let _PREV_GLOB = null;

export function setupGlobals() {
    if (_PREV_GLOB) {
        throw new Error("Globals already set!")
    }

    _PREV_GLOB = {
        window: globalThis.window,
        document: globalThis.doument,
        customElements: globalThis.customlements,
        HTMLElement: globalThis.HTMLElement,
        Node: globalThis.Node
    }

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
}

export function restoreGlobals() {
    Object.assign(globalThis, _PREV_GLOB);

    _PREV_GLOB = null;
}
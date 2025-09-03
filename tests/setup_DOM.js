import { parseHTML } from "npm:linkedom";

const {
    window,
    document,
    customElements,
    HTMLElement,
    // Event, seem to crash..? wonder why
    // CustomEvent,
    Node,
} = parseHTML(`<!doctype html><html><head></head><body></body></html>`);

globalThis.window = window;
globalThis.document = document;
globalThis.customElements = customElements;
globalThis.HTMLElement = HTMLElement;
// globalThis.Event = Event;
// globalThis.CustomEvent = CustomEvent;
globalThis.Node = Node;
////////////////////////////////////////////////// ROUTER

/**
 * Use the router as a decorator to your page opener. It will manage the browser history automatically.
 * Moreover, you can pass a new parameter to your page opener called call_type and override the history by setting it to "replace"
 * When call_type === "restore" (restore the page, say after a reload), the router would run get_page() (or read from the url).
 * In this case, page will be used if get_page is falsy.
 *
 * @template W
 * @param {Object} props
 * @param {function(W)} props.serve_page function that opens the pages
 * @param {function(Object | string): W} props.get_page pass popstate event or "restore" and get the current page - read the url pathname if left undefined
 * @param {function(W): [Object, string | URL | null]} props.put_page put a new page in the browser - argument of serve_page if left undefined
 * @returns {function(W, string)}
 */
function router({
	serve_page,
	get_page = () => globalThis.location.pathname,
	put_page = (page) => [{}, page],
}) {
	log("debug", "router", "Using jsPlus router");

	globalThis.addEventListener("popstate", (event) => {
		serve_page(get_page(event));
	});

	return (page, call_type) => {
		setTimeout(() => {
			if (call_type === "restore") {
				page = get_page("restore") || page;
			}
			const [page_state, url] = put_page(page);
			if (call_type === "replace") {
				history.replaceState(page_state, "", url);
			} else {
				history.pushState(page_state, "", url);
			}
			serve_page(page);
		});
	};
}

////////////////////////////////////////////////// CONNECT CALLBACK ELEMENT

class jsPlusConnect extends HTMLElement {
	#onconnect;

	/**
	 * @param {function(): void} onconnect function to run after connecting, jsPlusConnect will will be passed as "this" context
	 */
	constructor(onconnect) {
		super();
		this.style.setProperty("display", "none", "important");
		this.setAttribute("role", "none");

		this.#onconnect = function () {
			this.#onconnect = noop;
			onconnect.call(this);
		};
	}

	connectedCallback() {
		this.#onconnect();
	}
}
customElements.define("jsplus-connect", jsPlusConnect);

////////////////////////////////////////////////// MISC

function promise_wrap(fun, ...args) {
	try {
		return Promise.resolve(fun.call(this, ...args));
	} catch (e) {
		return Promise.reject(e);
	}
}

function is_promise(obj) {
	return typeof obj?.then === "function";
}

function log(type, source, ...messages) {
	console[type](`jsPlus ${source}:`, ...messages);
}

function noop() {}

export { is_promise, jsPlusConnect, log, noop, promise_wrap, router };

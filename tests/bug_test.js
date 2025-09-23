import "./setup_DOM.js";

Deno.test(async function broken_callback() {
	class CallbackTest extends HTMLElement {
		#callback;

		constructor(callback) {
			super();
			this.style.setProperty("display", "none", "important");
			this.setAttribute("role", "none");

			this.#callback = callback;
		}

		connectedCallback() {
			this.#callback();
		}
	}
	customElements.define("callback-test", CallbackTest);

	let nested = 0;
	const elem = new CallbackTest(function () {
		if (nested === 2) return;
		nested++;

		const p1 = document.createComment("");
		const p2 = document.createComment("");
		this.replaceWith(p1, p2);
		Promise.resolve().then(() => {
			p1.after(
				new CallbackTest(async function () {
					await 1;
					const p1 = document.createComment("");
					const p2 = document.createComment("");
					this.replaceWith(p1, p2);
					Promise.resolve().then(() =>
						p1.after(document.createElement("p"))
					);
				}),
			);
		});
	});
	document.body.append(elem);

	await new Promise((resolve) => setTimeout(resolve));

	document.querySelector("p");
	undefined;
});

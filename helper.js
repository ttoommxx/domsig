import { _$, _$$ } from "./jsPlus.js";

globalThis._$ = _$;
globalThis._$$ = _$$;

globalThis.$ = (query) => document.querySelector(query);
globalThis.$$ = (query) => document.querySelectorAll(query);

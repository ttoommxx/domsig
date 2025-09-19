import { _$ } from "./src/template.js";
import { _$$, _$$_remove } from "./src/component.js";
import { router } from "./src/utils.js";

const INFO = {
	VERSION: 10,
	START_TIME: new Date(),
	FUNCTIONS: ["_$", "_$$", "_$$_remove", "router"],
	PROPERTIES: ["_$.templates"],
};

// EXPORT

export { _$, _$$, _$$_remove, INFO, router };

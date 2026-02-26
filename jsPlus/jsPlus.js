import { _$ } from "./src/template.js";
import { _$$ } from "./src/component.js";
import { router } from "./src/utils.js";

const INFO = {
  VERSION: 10,
  START_TIME: new Date(),
  FUNCTIONS: ["_$", "_$$", "router"],
};

// EXPORT

export { _$, _$$, INFO, router };

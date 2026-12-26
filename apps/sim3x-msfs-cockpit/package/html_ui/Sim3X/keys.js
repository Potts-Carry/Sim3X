// The keys that the simulator tells its second display of. Each key it gives up goes to one of
// its two displays alone, and to which one we cannot choose. The panel is on the first, so this
// one passes on what it hears.
//
// SPDX-License-Identifier: AGPL-3.0-or-later
(() => {
  "use strict";

  // As in cockpit.js, which knows what each of them does.
  const HEARD = "sim3x_key";
  const OURS = /^(AP_|FLIGHT_LEVEL_CHANGE$|TOGGLE_FLIGHT_DIRECTOR$)/;

  const sdk = window.msfssdk || window;

  class Sim3XKeys {
    // The simulator gives its own things to every plugin. Only the bus is needed.
    constructor(binder) {
      this.binder = binder;
    }

    onInstalled() {
      const bus = this.binder.bus;
      const events = bus.getSubscriber().on("key_intercept");
      events.handle(({ key, value0 = 0 }) => {
        if (OURS.test(key)) {
          // To the other display as well, and not kept for whoever listens later.
          bus.getPublisher().pub(HEARD, { key, value0 }, true, false);
        }
      });
    }
  }

  if (typeof sdk.registerPlugin === "function") {
    sdk.registerPlugin(Sim3XKeys);
  } else {
    console.error("Sim3X: this display takes no plugins");
  }
})();

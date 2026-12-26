// The Sim3X panel on the primary display of a cockpit in Microsoft Flight Simulator 2024.
//
// The simulator's display loads this script as a plugin. It draws nothing of the avionics: it
// shows the pictures that `sim3x-display --cockpit` sends on this computer, over the simulator's
// own display, and sends back the hands of the crew. Without a present picture the simulator's
// display is seen and worked as always.
(function () {
  "use strict";

  const PANEL = "ws://127.0.0.1:46430/";
  const WIDTH = 1024;
  const HEIGHT = 768;
  // A picture that nobody has vouched for this long, in milliseconds, is no longer shown.
  const STALE = 1500;
  const LOOK_AGAIN = 2000;
  const HERE_EVERY = 500;
  // The panel shows to the screen that called last. Two screens that take the place from each other
  // with every call have it for less than this, in milliseconds.
  const SHORT = 30000;
  // As in adapters/sim3x-cockpit/src/server/page.rs.
  const REPLACED = "replaced";
  const PRESS = 80;
  // Longer than the 700 milliseconds after which the panel takes a key for held.
  const HELD = 900;

  // As in adapters/sim3x-cockpit/src/wire.rs.
  const GREETING = [0x53, 0x49, 0x4d, 0x33, 0x58, 0x43, 0x50, 0x54, 2, 0, 0];
  const SAME = 2, DARK = 3, TOUCH = 4, WHEEL = 5, CONTROL = 6, HERE = 7, PARTS = 8;
  const DOWN = 0, MOVE = 1, UP = 2, CANCEL = 3;
  const PRESSED = 0, RELEASED = 1, TURNED = 2;

  // The keys and knobs of the display that the panel has too: the number of the control, and by
  // how much it is turned, or 0 for a press. The simulator tells of a key once, when it is
  // pressed, and tells only of the one that clears whether it was held.
  const KEYS = {
    AS1000_PFD_COM_Large_INC: [0, 1], // LeftOuter
    AS1000_PFD_COM_Large_DEC: [0, -1], // LeftOuter
    AS1000_PFD_COM_Small_INC: [1, 1], // LeftInner
    AS1000_PFD_COM_Small_DEC: [1, -1], // LeftInner
    AS1000_PFD_COM_Push: [1, 0], // LeftInner
    AS1000_PFD_FMS_Lower_INC: [2, 1], // RightOuter
    AS1000_PFD_FMS_Lower_DEC: [2, -1], // RightOuter
    AS1000_PFD_FMS_Upper_INC: [3, 1], // RightInner
    AS1000_PFD_FMS_Upper_DEC: [3, -1], // RightInner
    AS1000_PFD_FMS_Upper_PUSH: [3, 0], // RightInner
    AS1000_PFD_ENT_Push: [3, 0], // RightInner
    AS1000_PFD_DIRECTTO: [4, 0], // DirectTo
    AS1000_PFD_MENU_Push: [5, 0], // Menu
    AS1000_PFD_CLR: [6, 0], // Back
    AS1000_PFD_CLR_Long: [6, 0, HELD], // Back
    AS1000_VNAV_TOGGLE: [16, 0], // VerticalNavMode
  };

  // The same for the keys that the cockpit sends to the simulator, not to a display.
  const EVENTS = {
    HEADING_BUG_INC: [7, 1], // Heading
    HEADING_BUG_DEC: [7, -1], // Heading
    AP_HDG_CURRENT_HDG_SET: [7, 0], // Heading
    AP_ALT_VAR_INC: [8, 1], // Altitude
    AP_ALT_VAR_DEC: [8, -1], // Altitude
    AP_MASTER: [9, 0], // Autopilot
    TOGGLE_FLIGHT_DIRECTOR: [10, 0], // Director
    AP_HDG_HOLD: [11, 0], // HeadingMode
    AP_PANEL_HEADING_HOLD: [11, 0], // HeadingMode
    AP_NAV1_HOLD: [12, 0], // NavMode
    AP_APR_HOLD: [13, 0], // ApproachMode
    AP_ALT_HOLD: [14, 0], // AltitudeMode
    AP_PANEL_ALTITUDE_HOLD: [14, 0], // AltitudeMode
    AP_VS_HOLD: [15, 0], // VerticalSpeedMode
    AP_PANEL_VS_HOLD: [15, 0], // VerticalSpeedMode
    FLIGHT_LEVEL_CHANGE: [17, 0], // AirspeedMode
    AP_VS_VAR_INC: [18, -1], // Wheel
    AP_VS_VAR_DEC: [18, 1], // Wheel
    AP_SPD_VAR_INC: [18, 1], // Wheel
    AP_SPD_VAR_DEC: [18, -1], // Wheel
  };
  // The simulator gets these as well, but from here: when it was asked to keep them it told of
  // each twice. The others, but for AP_MASTER, it has long given up to its second display, which
  // goes on taking them.
  const PASSED_ON = /^(HEADING_BUG|AP_HDG_CURRENT|AP_VS_VAR|AP_SPD_VAR)_/;
  // How keys.js, on the second display, tells of those that it hears.
  const HEARD = "sim3x_key";
  // The big ring of the altitude's knob turns by so many feet, the small one by a hundred.
  const THOUSAND = 1000;

  const sdk = window.msfssdk || window;
  const unheard = (error) =>
    console.error("Sim3X: the autopilot's keys do not reach the panel", error);

  class Screen {
    constructor(parent) {
      this.canvas = document.createElement("canvas");
      this.canvas.width = WIDTH;
      this.canvas.height = HEIGHT;
      this.canvas.style.cssText =
        "position:absolute;left:0;top:0;width:100%;height:100%;z-index:100000;display:none";
      parent.appendChild(this.canvas);
      this.context = this.canvas.getContext("2d");
      // The pictures that are being unpacked, the oldest first.
      this.coming = [];
      this.socket = null;
      this.shown = false;
      // The picture on the canvas is the one the panel sent last.
      this.drawn = false;
      this.greeted = false;
      // Parts of the last of them that are still to be sent.
      this.partsLeft = 0;
      this.dark = true;
      this.vouched = 0;
      this.called = -LOOK_AGAIN;
      this.said = 0;
      // How often in a row another screen has taken the place, and whether it is left to that one.
      this.taken = 0;
      this.gaveWay = false;
      this.isDown = false;
      // What is to be done when the first picture is shown.
      this.begins = null;
      this.hands();
      setInterval(() => this.look(), 250);
    }

    // Calls the panel, says that the screen is there, and takes an old picture away.
    look() {
      const now = Date.now();
      if (this.shown && now - this.vouched > STALE) {
        this.show(false);
      }
      if (this.socket === null) {
        if (!this.gaveWay && now - this.called >= LOOK_AGAIN) {
          this.called = now;
          this.call();
        }
      } else if (this.greeted && now - this.said >= HERE_EVERY) {
        this.here();
      }
    }

    call() {
      const socket = new WebSocket(PANEL);
      socket.binaryType = "arraybuffer";
      this.socket = socket;
      this.greeted = false;
      this.partsLeft = 0;
      this.coming = [];
      socket.onopen = () => {
        const size = [WIDTH & 255, WIDTH >> 8, HEIGHT & 255, HEIGHT >> 8];
        socket.send(new Uint8Array(GREETING.concat(size)).buffer);
      };
      socket.onmessage = (message) => {
        if (this.socket === socket && !this.hear(message.data)) {
          socket.close();
        }
      };
      socket.onclose = ({ reason }) => {
        if (this.socket === socket) {
          this.socket = null;
          this.dark = true;
          this.drawn = false;
          this.show(false);
          this.lost(reason);
        }
      };
      socket.onerror = () => {};
    }

    // The link has ended. A screen that is alone may hear once that another has its place: of a call
    // that it no longer knew of. Only the panel's own word counts, so that nothing stays dark because
    // a link broke.
    lost(reason) {
      const isShort = Date.now() - this.called < SHORT;
      this.taken = reason !== REPLACED ? 0 : isShort ? this.taken + 1 : 1;
      if (this.taken >= 2) {
        this.gaveWay = true;
        console.warn("Sim3X: another screen has the panel; this one leaves it to that");
      }
    }

    // Takes one message, and tells whether it means anything.
    hear(data) {
      const bytes = new Uint8Array(data);
      if (this.partsLeft > 0) {
        this.partsLeft -= 1;
        this.unpack(bytes, this.coming[this.coming.length - 1]);
        return true;
      }
      if (!this.greeted) {
        this.greeted =
          bytes.length === GREETING.length + 4 && GREETING.every((byte, at) => bytes[at] === byte);
        return this.greeted;
      }
      switch (bytes[0]) {
        case PARTS:
          this.partsLeft = bytes[1] + 256 * bytes[2];
          this.coming.push({ parts: [], packed: this.partsLeft });
          this.dark = false;
          this.draw();
          return true;
        case SAME:
          this.vouched = Date.now();
          this.show(this.drawn);
          return true;
        case DARK:
          this.dark = true;
          this.drawn = false;
          this.show(false);
          return true;
        default:
          return false;
      }
    }

    // Unpacks one part of a picture: its place, and a PNG. This engine shows nothing of pixels
    // that a script puts on a canvas, and does not say so; pictures it draws.
    unpack(bytes, picture) {
      const place = [bytes[0] + 256 * bytes[1], bytes[2] + 256 * bytes[3]];
      const part = new Image();
      const address = URL.createObjectURL(new Blob([bytes.slice(4)], { type: "image/png" }));
      picture.parts.push([part, place]);
      part.onload = () => {
        URL.revokeObjectURL(address);
        picture.packed -= 1;
        this.draw();
      };
      part.onerror = () => {
        URL.revokeObjectURL(address);
        console.error("Sim3X: a part of the picture cannot be drawn");
        // What is on the canvas is no longer what the panel thinks: begin again.
        if (this.coming.includes(picture) && this.socket !== null) {
          this.socket.close();
        }
      };
      part.src = address;
    }

    // Draws the pictures that are unpacked, in the order they came, each over the one before.
    draw() {
      while (this.coming.length > 0 && this.coming[0].packed === 0) {
        for (const [part, [left, top]] of this.coming.shift().parts) {
          this.context.drawImage(part, left, top);
        }
        // It may have gone dark in the meantime.
        if (!this.dark) {
          this.vouched = Date.now();
          this.drawn = true;
          this.show(true);
        }
        // Another picture comes for each that is drawn.
        this.here();
      }
    }

    show(shown) {
      if (this.shown !== shown) {
        this.shown = shown;
        this.canvas.style.display = shown ? "block" : "none";
        this.isDown = false;
        if (shown && this.begins !== null) {
          this.begins();
          this.begins = null;
        }
      }
    }

    say(bytes) {
      if (this.socket !== null && this.greeted && this.socket.readyState === 1) {
        this.socket.send(new Uint8Array(bytes).buffer);
      }
    }

    here() {
      this.said = Date.now();
      this.say([HERE, 0]);
    }

    // Says something with `numbers` in it, each in four bytes.
    sayNumbers(kind, first, numbers) {
      const body = new DataView(new ArrayBuffer(numbers.length * 4));
      numbers.forEach((number, at) => body.setFloat32(at * 4, number, true));
      const bytes = Array.from(new Uint8Array(body.buffer));
      this.say([kind, first.length + bytes.length].concat(first, bytes));
    }

    // The mouse on the picture, whose place is told in its pixels.
    hands() {
      const place = (event) => {
        const box = this.canvas.getBoundingClientRect();
        return [
          ((event.clientX - box.left) * WIDTH) / Math.max(box.width, 1),
          ((event.clientY - box.top) * HEIGHT) / Math.max(box.height, 1),
        ];
      };
      const touch = (event, phase) => {
        event.preventDefault();
        event.stopPropagation();
        this.sayNumbers(TOUCH, [phase], place(event));
      };
      this.canvas.addEventListener("mousedown", (event) => {
        this.isDown = true;
        touch(event, DOWN);
      });
      const goes = (name, phase) =>
        this.canvas.addEventListener(name, (event) => {
          if (this.isDown) {
            this.isDown = phase === MOVE;
            touch(event, phase);
          }
        });
      goes("mousemove", MOVE);
      goes("mouseup", UP);
      goes("mouseleave", CANCEL);
      this.canvas.addEventListener("wheel", (event) => {
        event.preventDefault();
        event.stopPropagation();
        this.sayNumbers(WHEEL, [], place(event).concat(-Math.sign(event.deltaY)));
      });
    }

    // Works the panel with a key out of `keys`, and tells whether it did.
    takes(keys, name, times = 1) {
      const key = Object.prototype.hasOwnProperty.call(keys, name) ? keys[name] : null;
      if (key === null || !this.shown) {
        return false;
      }
      const [control, by, lasts = PRESS] = key;
      if (by !== 0) {
        this.say([CONTROL, 3, control, TURNED, (by * times) & 255]);
      } else {
        this.say([CONTROL, 3, control, PRESSED, 0]);
        setTimeout(() => this.say([CONTROL, 3, control, RELEASED, 0]), lasts);
      }
      return true;
    }
  }

  // Has the simulator tell of the keys it gets. While the panel is not there the autopilot's key
  // works the simulator's autopilot as always; else only the panel's, since the two would fight
  // for the controls.
  function hearEvents(screen, bus) {
    const wait = sdk.KeyEventManager.getManager(bus);
    return wait.then((manager) => {
      const works = (key, value0) => {
        const times = key.startsWith("AP_ALT_VAR_") && value0 >= THOUSAND ? 10 : 1;
        return screen.takes(EVENTS, key, times);
      };
      const events = bus.getSubscriber();
      events.on("key_intercept").handle(({ key, value0 = 0, value1 = 0, value2 = 0 }) => {
        const taken = works(key, value0);
        if (PASSED_ON.test(key) || (!taken && key === "AP_MASTER")) {
          manager.triggerKey(key, true, value0, value1, value2);
        }
      });
      // What the simulator told its second display alone. The knobs whose keys it needs too are
      // left out: it gets them past us then, and would tell them here as well.
      events.on(HEARD).handle(({ key, value0 }) => {
        if (!PASSED_ON.test(key)) {
          works(key, value0);
        }
      });
      for (const key of Object.keys(EVENTS)) {
        manager.interceptKey(key, false);
      }
    });
  }

  class Sim3XPlugin {
    // The simulator gives its own things to every plugin. None is needed.
    constructor(binder) {
      this.binder = binder;
    }

    onInstalled() {
      const instrument = document.querySelector("wtg1000-pfd");
      // What is in here is dark while the display has no power.
      const powered = document.getElementById("Electricity") || instrument;
      if (powered === null) {
        console.error("Sim3X: this display has no place for the panel");
        return;
      }
      const screen = new Screen(powered);
      if (instrument !== null && typeof instrument.onInteractionEvent === "function") {
        const own = instrument.onInteractionEvent;
        // A key the panel took does not work the hidden display as well.
        instrument.onInteractionEvent = function (args) {
          if (!screen.takes(KEYS, args[0])) {
            own.call(this, args);
          }
        };
      }
      // Nothing in the simulator changes for a crew that never starts the panel.
      screen.begins = () => {
        try {
          hearEvents(screen, this.binder.bus).catch(unheard);
        } catch (error) {
          unheard(error);
        }
      };
    }
  }

  if (typeof sdk.registerPlugin === "function") {
    sdk.registerPlugin(Sim3XPlugin);
  } else {
    console.error("Sim3X: this display takes no plugins");
  }
})();

//! Shows the Sim3X panel on the pilot's screen of X-Plane's own 3D cockpit.
//!
//! The plugin has no avionics in it. `sim3x-display --cockpit` draws the panel in a program of
//! its own, and a [`Screen`](sim3x_cockpit::Screen) brings its picture here. X-Plane asks a
//! plugin to draw a cockpit device it has itself, so no aircraft has to be changed: any whose
//! cockpit has the device `G1000_PFD1` shows the panel. While there is no picture, X-Plane draws
//! its own instrument there and has all of its knobs.
//!
//! This and `sim-glass-shared` are the only crates of the repository in which unsafe code is
//! allowed, and nothing depends on this one. `raw` declares what is used of X-Plane's SDK, `sim`
//! and `gl` make safe calls of it, `shared` opens textures of the panel's program, `weather` tells
//! programs of X-Plane's air, `entry` is what X-Plane calls, and `plugin` is the rest, without
//! unsafe code. A panic ends in `entry` and leaves the plugin idle.
//!
//! `yoke` is by itself: it tells the avionics of the buttons on the yoke, whatever becomes of
//! the screen.
//!
//! It is built for Windows, with
//! `cargo build --release -p sim3x-xplane-plugin --features plugin`, and goes to
//! `Resources/plugins/sim3x/win_x64/sim3x.xpl` in X-Plane's folder.
//! `cargo test -p sim3x-xplane-plugin --features plugin` loads it into a stand-in for X-Plane.

#[cfg(all(windows, feature = "plugin"))]
mod aim;
#[cfg(all(windows, feature = "plugin"))]
mod entry;
#[cfg(all(windows, feature = "plugin"))]
mod gl;
#[cfg(all(windows, feature = "plugin"))]
mod plugin;
#[cfg(all(windows, feature = "plugin"))]
mod raw;
#[cfg(all(windows, feature = "plugin"))]
mod shared;
#[cfg(all(windows, feature = "plugin"))]
mod sim;
#[cfg(all(windows, feature = "plugin"))]
mod weather;
#[cfg(all(windows, feature = "plugin"))]
mod yoke;

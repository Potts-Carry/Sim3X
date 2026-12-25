//! The built plugin, loaded into a stand-in for X-Plane as X-Plane loads it.
//!
//! The panel's program is a [`Server`] of this test. OpenGL is a stand-in too, which draws
//! nothing but knows what X-Plane would not show. So this shows that the plugin loads, answers,
//! draws and leaves, not what is on the screen.

#![cfg(all(windows, feature = "plugin"))]
#![allow(
    unsafe_code,
    clippy::undocumented_unsafe_blocks,
    clippy::multiple_unsafe_ops_per_block,
    reason = "it calls C libraries it knows"
)]

#[cfg(test)]
mod loaded {
    use std::ffi::{c_char, c_int, c_void};
    use std::net::Ipv4Addr;
    use std::path::PathBuf;
    use std::time::{Duration, Instant};

    use libloading::Library;
    use sim3x_cockpit::xplane::COMMANDS;
    use sim3x_cockpit::{Control, Heard, Phase, Said, Server, Worked};

    const PATIENCE: Duration = Duration::from_secs(10);
    const PIXELS: usize = 1_024 * 768 * 4;

    /// The newest library `name` that cargo made for this test. It leaves some in folders of
    /// their own, beside the one this test is in.
    fn built(name: &str) -> PathBuf {
        let test = std::env::current_exe().unwrap();
        let mut found = Vec::new();
        for folder in test.ancestors().skip(1).take(5) {
            let own = std::fs::read_dir(folder).unwrap();
            let own = own.map(|entry| entry.unwrap().path().join("out").join(name));
            let beside = ["", "examples"].map(|under| folder.join(under).join(name));
            let all = own.chain(beside).filter(|path| path.is_file());
            found.extend(all.map(|path| (path.metadata().unwrap().modified().unwrap(), path)));
        }
        let newest = found.into_iter().max();
        newest.unwrap_or_else(|| panic!("{name} is not built")).1
    }

    /// X-Plane with the plugin in it. The plugin is unloaded first.
    struct XPlane {
        plugin: Option<Library>,
        xplm: Library,
        opengl: Library,
        _folder: tempfile::TempDir,
    }

    macro_rules! call {
    ($library:expr, $name:literal, ($($kind:ty),*) -> $gives:ty, $($value:expr),*) => {
        unsafe {
            let function = $library
                .get::<unsafe extern "C" fn($($kind),*) -> $gives>($name)
                .unwrap();
            function($($value),*)
        }
    };
}

    impl XPlane {
        fn start() -> Self {
            let folder = tempfile::tempdir().unwrap();
            let xplm = folder.path().join("XPLM_64.dll");
            std::fs::copy(built("xplm_stand_in.dll"), &xplm).unwrap();
            let plugin = folder.path().join("sim3x.xpl");
            std::fs::copy(built("sim3x_xplane_plugin.dll"), &plugin).unwrap();
            let opengl = folder.path().join("opengl32.dll");
            std::fs::copy(built("opengl_stand_in.dll"), &opengl).unwrap();
            // As in X-Plane, these libraries are there before any plugin, which gets them by name.
            let opengl = unsafe { Library::new(opengl) }.unwrap();
            let xplm = unsafe { Library::new(xplm) }.unwrap();
            let plugin = unsafe { Library::new(plugin) }.unwrap();
            let mut texts = [[0 as c_char; 256]; 3];
            let [name, signature, description] = &mut texts;
            type Text = *mut c_char;
            let started = call!(plugin, b"XPluginStart", (Text, Text, Text) -> c_int,
            name.as_mut_ptr(), signature.as_mut_ptr(), description.as_mut_ptr());
            assert_eq!(started, 1);
            assert!(texts.iter().all(|text| text[0] != 0 && text.contains(&0)));
            Self {
                plugin: Some(plugin),
                xplm,
                opengl,
                _folder: folder,
            }
        }

        fn plugin(&self) -> &Library {
            self.plugin.as_ref().unwrap()
        }

        fn enable(&self) {
            assert_eq!(call!(self.plugin(), b"XPluginEnable", () -> c_int,), 1);
        }

        fn disable(&self) {
            call!(self.plugin(), b"XPluginDisable", () -> (),);
        }

        /// Whether the plugin drew the screen in a frame. If it did, X-Plane has to show it.
        fn frame(&self) -> bool {
            call!(self.xplm, b"stand_in_frame", () -> (),);
            let drew = call!(self.xplm, b"stand_in_draw", () -> c_int,) == 0;
            let shown = call!(self.opengl, b"stand_in_shown", () -> c_int,) == 1;
            assert_eq!(drew, shown, "the screen is black, or not left as it was");
            drew
        }

        fn mouse(&self, x: c_int, y: c_int) {
            call!(self.xplm, b"stand_in_mouse", (c_int, c_int) -> (), x, y);
        }

        fn click(&self, status: c_int) -> c_int {
            call!(self.xplm, b"stand_in_click", (c_int) -> c_int, status)
        }

        fn aircraft(&self, fitted: bool, volts: f32) {
            call!(self.xplm, b"stand_in_aircraft", (c_int, f32) -> (), c_int::from(fitted), volts);
            let user = std::ptr::null_mut::<c_void>();
            call!(self.plugin(), b"XPluginReceiveMessage", (c_int, c_int, *mut c_void) -> (),
            0, 102, user);
        }

        /// Whether X-Plane goes on with a phase of the command of `control`.
        fn command(&self, control: Control, phase: c_int) -> bool {
            let of_it = |command: &sim3x_cockpit::xplane::Command| command.control == control;
            let index = COMMANDS.iter().position(of_it).unwrap();
            call!(self.xplm, b"stand_in_command", (usize, c_int) -> c_int, index, phase) == 1
        }

        /// Engages the servos or not, and tells whether they are engaged.
        fn servos(&self, engage: bool) -> bool {
            call!(self.xplm, b"stand_in_servos", (c_int) -> c_int, c_int::from(engage)) == 1
        }

        /// How many things of the plugin are left, and how often it did wrong.
        fn left(&self) -> (u64, u64) {
            let left = call!(self.xplm, b"stand_in_left", () -> u64,);
            (left >> 32, left & u64::from(u32::MAX))
        }

        fn log(&self) -> String {
            let mut text = vec![0_u8; 64 << 10];
            let length = call!(self.xplm, b"stand_in_log", (*mut u8, usize) -> usize,
            text.as_mut_ptr(), text.len());
            String::from_utf8(text[..length].to_vec()).unwrap()
        }
    }

    impl Drop for XPlane {
        fn drop(&mut self) {
            if let Some(plugin) = self.plugin.take() {
                call!(plugin, b"XPluginStop", () -> (),);
            }
        }
    }

    /// Works until `done` says so.
    fn until(what: &str, mut done: impl FnMut() -> bool) {
        let end = Instant::now() + PATIENCE;
        while !done() {
            assert!(Instant::now() < end, "{what} did not happen");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    fn heard(server: &Server, count: usize) -> Vec<Heard> {
        let mut heard = Vec::new();
        until("the hands", || {
            heard.extend(server.heard());
            heard.len() >= count
        });
        heard
    }

    /// One test, since the port is told to the plugin through the environment of the process.
    #[test]
    fn the_plugin_shows_the_panel_works_it_and_leaves_nothing() {
        let mut server = Server::listen((Ipv4Addr::LOCALHOST, 0).into(), || {}).unwrap();
        let address = server.address();
        // SAFETY: no other thread of this process reads its environment now.
        unsafe { std::env::set_var("SIM3X_COCKPIT_PORT", address.port().to_string()) }
        let xplane = XPlane::start();
        assert!(!xplane.frame(), "it draws before it is enabled");
        xplane.enable();
        assert!(!xplane.frame(), "it draws without a picture");
        assert!(
            xplane.command(Control::Menu, 0),
            "it takes a key of X-Plane's"
        );

        let picture = vec![90; PIXELS];
        until("the picture", || {
            server.show(Some(&picture));
            xplane.frame()
        });
        touches(&xplane, &mut server, &picture);
        keys(&xplane, &server);
        aircraft(&xplane, &mut server, &picture);

        // The panel's program ends, with the servos engaged, and comes again.
        assert!(xplane.servos(true));
        server.show(Some(&picture));
        until("a frame with the panel", || xplane.frame());
        assert!(xplane.servos(false));
        drop(server);
        until("X-Plane's own instrument", || !xplane.frame());
        until("the end of the servos", || {
            xplane.frame();
            !xplane.servos(false)
        });
        assert!(xplane.command(Control::Menu, 0));
        let mut server = Server::listen(address, || {}).unwrap();
        until("the picture after a new start", || {
            server.show(Some(&picture));
            xplane.frame()
        });

        xplane.disable();
        assert_eq!(xplane.left(), (0, 0), "{}", xplane.log());
        assert!(!xplane.frame());
        xplane.enable();
        until("the picture after enabling again", || {
            server.show(Some(&picture));
            xplane.frame()
        });
        let plugin = xplane.plugin();
        call!(plugin, b"XPluginStop", () -> (),);
        assert_eq!(xplane.left(), (0, 0), "{}", xplane.log());
        assert!(xplane.log().contains("drew the screen"), "{}", xplane.log());
    }

    fn touches(xplane: &XPlane, server: &mut Server, picture: &[u8]) {
        let touch = |phase, at| Heard::Said(Said::Touch { phase, at });
        assert_eq!(xplane.click(1), -1, "it takes clicks beside the screen");
        xplane.mouse(100, 67);
        xplane.frame();
        assert_eq!(xplane.click(1), 1);
        xplane.mouse(110, 67);
        assert_eq!(xplane.click(2), 1);
        xplane.mouse(-1, 0);
        xplane.frame();
        assert_eq!(xplane.click(3), 1, "the finger that went down is lifted");
        let expected = [
            touch(Phase::Down, [100.5, 700.5]),
            touch(Phase::Move, [110.5, 700.5]),
            touch(Phase::Up, [110.5, 700.5]),
        ];
        assert_eq!(heard(server, 3), expected);
        xplane.frame();
        assert_eq!(xplane.click(1), -1);
        server.show(Some(picture));
    }

    fn keys(xplane: &XPlane, server: &Server) {
        let said = |control, worked| Heard::Said(Said::Control(control, worked));
        assert!(!xplane.command(Control::Menu, 0));
        assert!(!xplane.command(Control::Menu, 1));
        assert!(!xplane.command(Control::Menu, 2));
        assert!(!xplane.command(Control::RightOuter, 0));
        assert!(!xplane.command(Control::RightOuter, 2));
        let expected = [
            said(Control::Menu, Worked::Pressed),
            said(Control::Menu, Worked::Released),
            said(Control::RightOuter, Worked::Turned(1)),
        ];
        assert_eq!(heard(server, 3), expected);
    }

    fn aircraft(xplane: &XPlane, server: &mut Server, picture: &[u8]) {
        // One without the screen keeps its own knobs, and its mouse.
        xplane.aircraft(false, -1.0);
        xplane.mouse(10, 10);
        server.show(Some(picture));
        xplane.frame();
        assert_eq!(xplane.click(1), -1);
        assert!(xplane.command(Control::Menu, 0));
        // One without power shows nothing that could be touched.
        xplane.aircraft(true, 0.0);
        server.show(Some(picture));
        for _ in 0..3 {
            assert!(!xplane.frame(), "the screen is lit without power");
        }
        assert_eq!(xplane.click(1), -1);
        xplane.aircraft(true, 1.0);
        xplane.mouse(-1, 0);
        server.show(Some(picture));
        assert!(xplane.frame(), "the screen is dark with power");
        // The log tells why, once for each change.
        xplane.frame();
        xplane.frame();
        let log = xplane.log();
        let told = |line: &str| log.matches(line).count();
        assert_eq!(
            told("no power; X-Plane asks for it: true, has it: true, volts: 0.000"),
            1,
            "{log}"
        );
        assert!(
            told("shows the panel; X-Plane asks for it: true, has it: true, volts: 1.000") >= 1,
            "{log}"
        );
    }
}

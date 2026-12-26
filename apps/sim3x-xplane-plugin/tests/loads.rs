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
    use std::ffi::{CString, c_char, c_int, c_void};
    use std::net::Ipv4Addr;
    use std::path::PathBuf;
    use std::time::{Duration, Instant};

    use libloading::Library;
    use sim3x_cockpit::xplane::COMMANDS;
    use sim3x_cockpit::xplane::yoke::BUTTONS;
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
        folder: tempfile::TempDir,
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

    mod sharing;
    mod weather;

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
                folder,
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

        /// Whether OpenGL can share textures, and is done with all it was told.
        fn shares(&self, shares: bool, idle: bool) {
            let (shares, idle) = (c_int::from(shares), c_int::from(idle));
            call!(self.opengl, b"stand_in_shares", (c_int, c_int) -> (), shares, idle);
        }

        /// What OpenGL was asked about shared textures since this was last called.
        fn events(&self) -> String {
            let mut text = vec![0_u8; 4 << 10];
            let length = call!(self.opengl, b"stand_in_events", (*mut u8, usize) -> usize,
                text.as_mut_ptr(), text.len());
            String::from_utf8(text[..length].to_vec()).unwrap()
        }

        fn bound(&self) -> c_int {
            call!(self.xplm, b"stand_in_bound", () -> c_int,)
        }

        fn wheel(&self, clicks: c_int) -> c_int {
            call!(self.xplm, b"stand_in_wheel", (c_int) -> c_int, clicks)
        }

        /// Puts the mouse on the desktop, and X-Plane does not say what it is over.
        fn pointer(&self, x: c_int, y: c_int) {
            call!(self.xplm, b"stand_in_pointer", (c_int, c_int) -> (), x, y);
        }

        /// The user's aircraft has its screen on a wall 0.4 m wide and 0.3 m high, a metre
        /// before the eye and in the middle of what it sees.
        fn own_aircraft(&self) {
            let folder = self.folder.path();
            let object = "VT -0.2 -0.15 0 0 0 1 0 0\nVT 0.2 -0.15 0 0 0 1 1 0\n\
                VT 0.2 0.15 0 0 0 1 1 1\nVT -0.2 0.15 0 0 0 1 0 1\nIDX10 0 1 2 0 2 3\n\
                ATTR_cockpit_device G1000_PFD1 1 1 1\nTRIS 0 6\n";
            std::fs::create_dir(folder.join("objects")).unwrap();
            std::fs::write(folder.join("objects/wall.obj"), object).unwrap();
            let file = folder.join("own.acf");
            std::fs::write(&file, "P _obja/0/_v10_att_file_stl wall.obj\n").unwrap();
            let file = CString::new(file.to_str().unwrap()).unwrap();
            call!(self.xplm, b"stand_in_file", (*const c_char) -> (), file.as_ptr());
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
            self.command_named(COMMANDS.iter().find(|of| of_it(of)).unwrap().name, phase)
        }

        /// The same of the command `name`.
        fn command_named(&self, name: &str, phase: c_int) -> bool {
            let name = CString::new(name).unwrap();
            call!(self.xplm, b"stand_in_command", (*const c_char, c_int) -> c_int,
                name.as_ptr(), phase)
                == 1
        }

        /// The buttons on the yoke, as others read them.
        fn buttons(&self) -> c_int {
            let name = CString::new(BUTTONS).unwrap();
            call!(self.xplm, b"stand_in_published", (*const c_char) -> c_int, name.as_ptr())
        }

        /// Engages the servos or not, and tells whether they are engaged.
        fn servos(&self, engage: bool) -> bool {
            call!(self.xplm, b"stand_in_servos", (c_int) -> c_int, c_int::from(engage)) == 1
        }

        fn release_servos(&self) {
            let engaged = call!(self.xplm, b"stand_in_servos", (c_int) -> c_int, -1);
            assert_eq!(engaged, 0);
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
            heard.extend(server.heard().into_iter().map(|(_, heard)| heard));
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
        let air = weather::free();
        // SAFETY: as above.
        unsafe { std::env::set_var("SIM3X_AIR_PORT", air.port().to_string()) }
        let xplane = XPlane::start();
        assert!(!xplane.frame(), "it draws before it is enabled");
        xplane.enable();
        assert!(!xplane.frame(), "it draws without a picture");
        assert!(
            xplane.command(Control::Menu, 0),
            "it takes a key of X-Plane's"
        );

        // No panel's program has said a word yet.
        yoke(&xplane);
        let picture = vec![90; PIXELS];
        until("the picture", || {
            server.show(Some(&picture));
            xplane.frame()
        });
        touches(&xplane, &mut server, &picture);
        cockpit(&xplane, &mut server, &picture);
        keys(&xplane, &server);
        aircraft(&xplane, &mut server, &picture);

        // The panel's program ends, with the servos engaged, and comes again.
        assert!(xplane.servos(true));
        server.show(Some(&picture));
        until("a frame with the panel", || xplane.frame());
        assert!(xplane.servos(false));
        drop(server);
        yoke(&xplane);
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
        assert_eq!(xplane.buttons(), -1);
        assert!(!xplane.frame());
        weather::told(&xplane, air);
        xplane.enable();
        until("the picture after enabling again", || {
            server.show(Some(&picture));
            xplane.frame()
        });
        xplane.disable();
        xplane.shares(true, true);
        xplane.enable();
        sharing::shared(&xplane, server, &picture);
        let plugin = xplane.plugin();
        call!(plugin, b"XPluginStop", () -> (),);
        assert_eq!(xplane.left(), (0, 0), "{}", xplane.log());
        assert!(xplane.log().contains("drew the screen"), "{}", xplane.log());
        let offer = "has GL_EXT_memory_object_win32; lacks GL_EXT_semaphore; \
            lacks GL_EXT_semaphore_win32; device 000102030405060708090a0b0c0d0e0f";
        assert!(xplane.log().contains(offer), "{}", xplane.log());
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

    /// The mouse on a screen in the 3D cockpit of which X-Plane does not tell.
    fn cockpit(xplane: &XPlane, server: &mut Server, picture: &[u8]) {
        // The window is 1280 by 800, so the screen is 320 by 240 around its middle.
        xplane.pointer(640, 400);
        xplane.frame();
        assert_eq!(xplane.click(1), -1, "nobody knows where the screen is");
        xplane.own_aircraft();
        xplane.aircraft(true, 1.0);
        for beside in [[478, 400], [802, 400], [640, 278], [640, 522]] {
            let [x, y] = beside;
            xplane.pointer(x, y);
            xplane.frame();
            assert_eq!((xplane.click(1), xplane.wheel(1)), (-1, -1), "{x}, {y}");
        }
        xplane.pointer(560, 460);
        xplane.frame();
        assert_eq!((xplane.click(1), xplane.click(3)), (1, 1));
        assert_eq!(xplane.wheel(-2), 1);
        let near = |at: [f32; 2]| (at[0] - 256.0).abs() <= 2.0 && (at[1] - 192.0).abs() <= 2.0;
        let said = heard(server, 3);
        assert!(
            matches!(said.as_slice(), [
                Heard::Said(Said::Touch { phase: Phase::Down, at: down }),
                Heard::Said(Said::Touch { phase: Phase::Up, at: up }),
                Heard::Said(Said::Wheel { at: wheel, rows: -2.0 }),
            ] if near(*down) && near(*up) && near(*wheel)),
            "{said:?}"
        );
        let log = xplane.log();
        let told = log.matches("the mouse wheel is turned in the 3D cockpit, by -2");
        assert_eq!(told.count(), 1, "{log}");
        assert!(log.contains("the mouse is on the screen in the 3D cockpit"));
        xplane.pointer(0, 0);
        xplane.frame();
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

    /// X-Plane goes on with the buttons on the yoke, and others can read them.
    fn yoke(xplane: &XPlane) {
        for (name, number) in [
            ("sim/autopilot/servos_off_any", 1),
            ("sim/flight_controls/pitch_trim_up", 2),
            ("sim/flight_controls/pitch_trim_down", 4),
            ("sim/autopilot/take_off_go_around", 8),
        ] {
            until("the yoke let go of", || xplane.buttons() == 0);
            for phase in 0..3 {
                assert!(xplane.command_named(name, phase), "{name} is taken away");
                assert_eq!(xplane.buttons(), number, "{name} in {phase}");
            }
        }
    }

    /// While the panel is not shown and the servos of the avionics have the controls, the key of
    /// the autopilot disconnects them, and X-Plane does not hear of it. The next is X-Plane's.
    fn own_key(xplane: &XPlane) {
        until("the yoke let go of", || xplane.buttons() == 0);
        assert!(xplane.servos(true));
        for phase in 0..3 {
            assert!(!xplane.command(Control::Autopilot, phase), "in {phase}");
            assert_eq!(xplane.buttons(), 1, "in {phase}");
        }
        assert!(xplane.command(Control::Director, 0));
        assert!(xplane.command(Control::Director, 2));
        until("the disconnect let go of", || xplane.buttons() == 0);
        xplane.release_servos();
        for phase in 0..3 {
            assert!(xplane.command(Control::Autopilot, phase), "in {phase}");
        }
        assert_eq!(xplane.buttons(), 0);
    }

    fn aircraft(xplane: &XPlane, server: &mut Server, picture: &[u8]) {
        // One without the screen keeps its own knobs, and its mouse.
        xplane.aircraft(false, -1.0);
        xplane.mouse(10, 10);
        server.show(Some(picture));
        xplane.frame();
        assert_eq!(xplane.click(1), -1);
        assert!(xplane.command(Control::Menu, 0));
        own_key(xplane);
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

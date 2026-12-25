//! A page that keeps what it has drawn, and draws each part over it.

use super::*;

const PIXELS: usize = (SIZE[0] * SIZE[1]) as usize;

struct Drawn {
    page: TcpStream,
    canvas: Vec<u8>,
}

impl Drawn {
    /// A page that has just been loaded: on its canvas is what no picture has.
    fn load(server: &Server) -> Self {
        let before = server.shared.viewer.lock().unwrap().1;
        let (mut page, _) = call(server, "Origin: coui://html_ui\r\n");
        let mut hello = Vec::new();
        wire::greet(&mut hello, SIZE).unwrap();
        say(&mut page, 2, &hello);
        hear(&mut page);
        let end = Instant::now() + Duration::from_secs(10);
        while server.shared.viewer.lock().unwrap().1 == before {
            assert!(Instant::now() < end, "it is not shown to");
        }
        let canvas = [9, 9, 9, 255].repeat(PIXELS);
        Self { page, canvas }
    }

    fn here(&mut self) {
        let mut here = Vec::new();
        wire::write_told(&mut here, Told::Here).unwrap();
        say(&mut self.page, 2, &here);
    }

    /// Draws the next picture, and says that it has. How many pixels came.
    fn draw(&mut self) -> usize {
        let (_, head) = hear(&mut self.page);
        assert_eq!((head[0], head[2]), (8, 0), "no picture");
        let mut came = 0;
        for _ in 0..head[1] {
            let (_, part) = hear(&mut self.page);
            let [left, top] = [part[0], part[2]].map(usize::from);
            let format = image::ImageFormat::Png;
            let part = image::load_from_memory_with_format(&part[4..], format).unwrap();
            for (x, y, pixel) in part.into_rgba8().enumerate_pixels() {
                let at = ((top + y as usize) * SIZE[0] as usize + left + x as usize) * 4;
                if pixel.0[3] == 255 {
                    self.canvas[at..at + 4].copy_from_slice(&pixel.0);
                    came += 1;
                }
            }
        }
        self.here();
        came
    }
}

/// A picture in which the pixels up to `count` are lit.
fn lit(count: usize) -> Vec<u8> {
    let mut rgba = [1, 2, 3, 255].repeat(PIXELS);
    rgba[..count * 4].fill(255);
    rgba
}

#[test]
fn every_page_begins_with_the_whole_picture() {
    let mut server = Server::listen((Ipv4Addr::LOCALHOST, 0).into(), || {}).unwrap();
    // The picture is the same for the second page as for the first.
    for _ in 0..2 {
        let mut drawn = Drawn::load(&server);
        server.show(Some(&lit(1)));
        assert_eq!(drawn.draw(), PIXELS);
        assert!(drawn.canvas == lit(1));
        server.show(Some(&lit(2)));
        assert_eq!(drawn.draw(), 1);
        assert!(drawn.canvas == lit(2));
        server.show(Some(&lit(1)));
        drawn.draw();
    }
}

#[test]
fn pictures_that_are_left_out_leave_nothing_wrong() {
    let mut server = Server::listen((Ipv4Addr::LOCALHOST, 0).into(), || {}).unwrap();
    let mut drawn = Drawn::load(&server);
    // The page is behind, so most of them never go.
    for count in 1..=40 {
        server.show(Some(&lit(count)));
    }
    let end = Instant::now() + Duration::from_secs(10);
    while drawn.canvas != lit(40) {
        assert!(Instant::now() < end, "the last picture does not come");
        drawn.draw();
    }
}

#[test]
fn a_page_that_was_not_run_for_a_time_gets_the_whole_picture() {
    let mut server = Server::listen((Ipv4Addr::LOCALHOST, 0).into(), || {}).unwrap();
    let mut drawn = Drawn::load(&server);
    server.show(Some(&lit(1)));
    drawn.draw();
    std::thread::sleep(Duration::from_millis(1_700));
    // What it had drawn is lost.
    drawn.canvas.fill(0);
    let heard = |server: &Server| {
        let viewer = server.shared.viewer.lock().unwrap().0.clone().unwrap();
        viewer.has_come_back()
    };
    drawn.here();
    let end = Instant::now() + Duration::from_secs(10);
    while !heard(&server) {
        assert!(Instant::now() < end, "it is not heard");
    }
    server.show(Some(&lit(2)));
    assert_eq!(drawn.draw(), PIXELS);
    assert!(drawn.canvas == lit(2));
}

#[test]
fn a_page_can_be_sent_parts_that_hide_all_under_them() {
    let mut server = Server::listen((Ipv4Addr::LOCALHOST, 0).into(), || {}).unwrap();
    server.send_opaque();
    let mut drawn = Drawn::load(&server);
    server.show(Some(&lit(0)));
    drawn.draw();
    let mut ends = lit(1);
    ends[PIXELS * 4 - 1 - 3..][..3].fill(255);
    server.show(Some(&ends));
    assert_eq!(drawn.draw(), PIXELS);
    assert!(drawn.canvas == ends);
}

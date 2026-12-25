//! A stand-in for FlightGear: its property tree, and its generic protocol by the rules of
//! its `generic.cxx`, from the files and the command line this program gives it.

mod aircraft;

use std::collections::BTreeMap;
use std::net::{SocketAddr, UdpSocket};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

pub(crate) use aircraft::Aircraft;

/// Longer than any line takes, even on a busy computer.
pub(crate) const PATIENCE: Duration = Duration::from_secs(20);

/// The properties; those not named are ones the aircraft does not have.
#[derive(Debug, Clone, Default)]
pub(crate) struct Tree(BTreeMap<String, String>);

impl Tree {
    pub(crate) fn set(&mut self, node: &str, value: impl ToString) {
        self.0.insert(node.to_owned(), value.to_string());
    }

    pub(crate) fn number(&self, node: &str) -> Option<f64> {
        self.0.get(node)?.parse().ok()
    }
}

/// One piece of a line, as a protocol file describes it.
#[derive(Debug, Clone)]
struct Chunk {
    node: String,
    kind: String,
    format: String,
}

/// A protocol file.
#[derive(Debug, Clone)]
pub(crate) struct Protocol(Vec<Chunk>);

impl Protocol {
    pub(crate) fn read(folder: &Path, name: &str) -> Self {
        let path = folder.join(format!("Protocol/{name}.xml"));
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(between(&text, "line_separator"), Some("newline"));
        assert_eq!(between(&text, "var_separator"), Some("tab"));
        let chunk = |line: &str| {
            Some(Chunk {
                node: between(line, "node")?.to_owned(),
                kind: between(line, "type")?.to_owned(),
                format: between(line, "format").unwrap_or_default().to_owned(),
            })
        };
        Self(text.lines().filter_map(chunk).collect())
    }

    /// The line FlightGear sends: every value as text, and nothing for a property that is
    /// not there.
    pub(crate) fn line(&self, tree: &Tree) -> String {
        let words = self.0.iter().map(|chunk| {
            assert_eq!(chunk.kind, "string");
            let value = tree.0.get(&chunk.node).map_or("", String::as_str);
            chunk.format.replace("%s", value)
        });
        words.collect::<Vec<_>>().join("\t") + "\n"
    }

    /// Sets the properties from a line, as FlightGear does with doubles: a word that is no
    /// number is a zero.
    fn take(&self, line: &str, tree: &mut Tree) {
        let line = line
            .strip_suffix('\n')
            .expect("FlightGear wants a whole line");
        for (chunk, word) in self.0.iter().zip(line.split('\t')) {
            assert_eq!(chunk.kind, "double");
            tree.set(&chunk.node, word.parse::<f64>().unwrap_or_default());
        }
    }
}

fn between<'a>(text: &'a str, tag: &str) -> Option<&'a str> {
    let (_, rest) = text.split_once(&format!("<{tag}>"))?;
    Some(rest.split_once(&format!("</{tag}>"))?.0)
}

/// The two ports it listens on, which a user is to choose before anything starts.
#[derive(Debug)]
pub(crate) struct Inputs {
    servos: UdpSocket,
    settings: UdpSocket,
}

impl Inputs {
    pub(crate) fn on_any_port() -> Self {
        let bound = || {
            let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
            socket.set_read_timeout(Some(PATIENCE)).unwrap();
            socket
        };
        Self {
            servos: bound(),
            settings: bound(),
        }
    }

    pub(crate) fn ports(&self) -> [u16; 2] {
        [&self.servos, &self.settings].map(|socket| socket.local_addr().unwrap().port())
    }
}

/// FlightGear running, with an aircraft in it.
#[derive(Debug)]
pub(crate) struct StandIn {
    pub(crate) tree: Tree,
    pub(crate) aircraft: Aircraft,
    out: Protocol,
    servos: Protocol,
    settings: Protocol,
    socket: UdpSocket,
    host: SocketAddr,
    inputs: Arc<Inputs>,
}

impl StandIn {
    /// Starts it with the `command` this program tells the user. It listens on `inputs`,
    /// whose ports the command must name.
    pub(crate) fn start(command: &str, inputs: Arc<Inputs>) -> Self {
        // No word has a space in it here, and so quotes stand only around a whole one.
        let words: Vec<&str> = command
            .split_whitespace()
            .filter(|word| *word != "\\")
            .map(|word| word.trim_matches(['"', '\'']))
            .collect();
        assert_eq!(words[0], "fgfs");
        let folder = words.iter().find_map(|word| word.strip_prefix("--data="));
        let folder = PathBuf::from(folder.unwrap());
        let channels: Vec<Vec<&str>> = words
            .iter()
            .filter_map(|word| word.strip_prefix("--generic="))
            .map(|config| config.split(',').collect())
            .collect();
        let [out, servos, settings] = channels.as_slice() else {
            panic!("{command}")
        };
        let [servos_port, settings_port] = inputs.ports().map(|port| port.to_string());
        assert_eq!(out[..2], ["socket", "out"]);
        assert_eq!(servos[..2], ["socket", "in"]);
        assert_eq!(settings[..2], ["socket", "in"]);
        assert_eq!([servos[4], settings[4]], [servos_port, settings_port]);
        for channel in &channels {
            assert_eq!(channel[5], "udp");
            assert!(channel[2].parse::<f64>().unwrap() > 0.0);
        }
        Self {
            tree: Aircraft::default().tree(),
            aircraft: Aircraft::default(),
            out: Protocol::read(&folder, out[6]),
            servos: Protocol::read(&folder, servos[6]),
            settings: Protocol::read(&folder, settings[6]),
            socket: UdpSocket::bind("127.0.0.1:0").unwrap(),
            host: format!("{}:{}", out[3], out[4]).parse().unwrap(),
            inputs,
        }
    }

    /// Flies for `dt_s` with the controls where they are.
    pub(crate) fn fly(&mut self, dt_s: f64) {
        self.aircraft.fly(&self.tree, dt_s);
        self.aircraft.show(&mut self.tree);
    }

    /// Sends a record of the properties as they are.
    pub(crate) fn send(&self) {
        let line = self.out.line(&self.tree);
        self.send_line(&line);
    }

    pub(crate) fn send_line(&self, line: &str) {
        let sent = self.socket.send_to(line.as_bytes(), self.host).unwrap();
        assert_eq!(sent, line.len());
    }

    pub(crate) fn line(&self) -> String {
        self.out.line(&self.tree)
    }

    /// Waits for the controls the host sent, and moves them.
    pub(crate) fn take_controls_blocking(&mut self) {
        let line = received(&self.inputs.servos).expect("no controls came");
        self.servos.take(&line, &mut self.tree);
    }

    /// Waits for the settings the host sent, and takes them.
    pub(crate) fn take_settings_blocking(&mut self) {
        let line = received(&self.inputs.settings).expect("no settings came");
        self.settings.take(&line, &mut self.tree);
    }

    /// Whether controls have come that were not taken.
    pub(crate) fn has_controls(&self) -> bool {
        let socket = &self.inputs.servos;
        socket.set_nonblocking(true).unwrap();
        let has = received(socket).is_some();
        socket.set_nonblocking(false).unwrap();
        has
    }
}

fn received(socket: &UdpSocket) -> Option<String> {
    let mut buffer = [0; 2_048];
    let length = socket.recv(&mut buffer).ok()?;
    Some(String::from_utf8(buffer[..length].to_vec()).unwrap())
}

//! The bytes of the commands, as they go over the link.

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write;

use crate::command::Command;

/// Every variant with its bytes, as they have been sent until now.
const SENT: &str = include_str!("sent.txt");

/// No enumeration of the commands has as many variants.
const VARIANTS: u8 = 32;
/// Zeros enough to fill the longest command.
const REST: usize = 512;

/// The variants `command` is made of, without its values.
fn name(command: &Command) -> String {
    let whole = format!("{command:?}");
    let head = whole.split(['{', '[']).next().unwrap_or_default();
    let words = head.split(|letter: char| !letter.is_ascii_alphanumeric());
    let variants = words.filter(|word| word.starts_with(|first: char| first.is_ascii_uppercase()));
    variants.collect::<Vec<_>>().join(" ")
}

/// One command of each variant, found by its number: whatever three bytes and zeros after them
/// are read as is written down once, with the bytes it is sent as.
fn sent() -> String {
    let mut known = BTreeSet::new();
    let mut lines = String::new();
    for first in 0..VARIANTS {
        for second in 0..VARIANTS {
            for third in 0..VARIANTS {
                let mut bytes = [0; REST];
                bytes[..3].copy_from_slice(&[first, second, third]);
                let Ok(command) = postcard::from_bytes::<Command>(&bytes) else {
                    continue;
                };
                let name = name(&command);
                if !known.insert(name.clone()) {
                    continue;
                }
                write!(lines, "{name}:").unwrap();
                for byte in postcard::to_allocvec(&command).unwrap() {
                    write!(lines, " {byte:02x}").unwrap();
                }
                lines.push('\n');
            }
        }
    }
    lines
}

/// A display and its avionics may be of two builds. When this fails, a command has other bytes
/// than before: raise the version of the link, and write the new bytes into the file.
#[test]
fn every_command_is_sent_as_the_same_bytes_as_before() {
    let now = sent();
    for (now, before) in now.lines().zip(SENT.lines()) {
        assert_eq!(now, before);
    }
    assert_eq!(now.lines().count(), SENT.lines().count(), "{now}");
}

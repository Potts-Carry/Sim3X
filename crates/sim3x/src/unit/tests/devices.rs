//! Pairing the display with a device of the crew.

use super::crew::Crew;
use crate::unit::Key;
use crate::unit::act::{Act, Entry, KeyCap, Popup, Setup, TextFor};
use sim3x_avionics::command::{Command, RadioCommand};
use sim3x_avionics::suite::radios::{DeviceLink, LinkCommand, LinkStage, Wireless};

fn send(command: LinkCommand) -> Act {
    Act::Send(Command::Radio(RadioCommand::Link(command)))
}

fn link(crew: &Crew) -> &Wireless {
    &crew.flier.suite.radios.wireless
}

/// A crew at the page of the setup, with a tablet and a telephone aboard.
fn at_the_page() -> Crew {
    let mut crew = Crew::aboard();
    crew.key(Key::Menu);
    crew.key(Key::Menu);
    crew.tap(&Act::Open(Popup::SetupMenu));
    crew.tap(&Act::Open(Popup::Setup(Setup::Devices)));
    crew
}

/// The same with the tablet paired.
fn paired() -> Crew {
    let mut crew = at_the_page();
    crew.tap(&send(LinkCommand::Switch(true)));
    crew.pass(0.2);
    crew.tap(&send(LinkCommand::Pair("Tablet".into())));
    crew.pass(0.1);
    crew.tap(&send(LinkCommand::Confirm(true)));
    crew.pass(0.1);
    crew
}

#[test]
fn a_tablet_is_paired_in_the_setup() {
    let mut crew = at_the_page();
    assert_eq!(crew.lettered("Bluetooth is off"), 1);
    crew.tap(&send(LinkCommand::Switch(true)));
    crew.pass(0.2);
    assert_eq!(crew.lettered("Not Paired"), 2);
    let pair = send(LinkCommand::Pair("Tablet".into()));
    crew.tap(&pair);
    crew.pass(0.1);
    let LinkStage::Asking { passkey, .. } = link(&crew).stage else {
        panic!("the key has to be confirmed");
    };
    let asked = format!("Bluetooth passkey is {passkey:06}");
    assert_eq!(crew.lettered(&asked), 1);
    crew.tap(&send(LinkCommand::Confirm(false)));
    assert!(link(&crew).paired.is_empty());
    crew.tap(&pair);
    crew.pass(0.1);
    crew.tap(&send(LinkCommand::Confirm(true)));
    crew.pass(0.1);
    assert_eq!(crew.lettered("Not Paired"), 1, "the telephone is left");
    assert_eq!(crew.lettered("Connected"), 1);
    crew.tap(&send(LinkCommand::Disconnect("Tablet".into())));
    crew.pass(0.1);
    assert_eq!(crew.lettered("Not Connected"), 1);
    crew.tap(&send(LinkCommand::Connect("Tablet".into())));
    assert!(link(&crew).is_connected("Tablet"));
}

#[test]
fn paired_devices_are_managed_from_the_menu_of_the_page() {
    let mut crew = paired();
    crew.key(Key::Menu);
    crew.tap(&Act::Instead(Popup::Setup(Setup::PairedDevices)));
    crew.tap(&send(LinkCommand::Reconnect("Tablet".into(), false)));
    assert!(!link(&crew).paired[0].reconnects);
    let forget = send(LinkCommand::Forget("Tablet".into()));
    let ask = Popup::asking("Forget Tablet?", forget.clone());
    crew.tap(&Act::Open(ask));
    crew.tap(&Act::All(vec![Act::Close, forget]));
    assert!(link(&crew).paired.is_empty());
    assert_eq!(crew.lettered("No Paired Devices"), 1);
    crew.key(Key::Back);
    assert_eq!(crew.top(), Some(&Popup::Setup(Setup::Devices)));
}

#[test]
fn the_display_is_named_and_put_back_from_the_menu_of_the_page() {
    let mut crew = paired();
    crew.key(Key::Menu);
    crew.tap(&Act::Enter(Entry::Text(TextFor::DisplayName)));
    for letter in "2".chars() {
        crew.tap(&Act::Key(KeyCap::Type(letter)));
    }
    crew.tap(&Act::Key(KeyCap::Enter));
    assert!(link(&crew).name.contains('2'), "{}", link(&crew).name);
    let connected = link(&crew).paired[0].link;
    assert_eq!(connected, DeviceLink::Connected);

    while crew.top() != Some(&Popup::Setup(Setup::Devices)) {
        crew.key(Key::Back);
    }
    crew.key(Key::Menu);
    let restore = send(LinkCommand::RestoreDefault);
    let question = "Switch Bluetooth off and forget all devices?";
    crew.tap(&Act::Instead(Popup::asking(question, restore.clone())));
    crew.tap(&Act::All(vec![Act::Close, restore]));
    assert_eq!(*link(&crew).name, *"PFD1");
    assert!(!link(&crew).on && link(&crew).paired.is_empty());
}

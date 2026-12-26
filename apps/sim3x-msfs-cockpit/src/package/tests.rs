//! The package on the disk, and what its script has in common with the panel's end.

use serde_json::Value;
use sim3x_cockpit::{Control, DEFAULT_PORT};

use super::*;

const SCRIPT: &str = include_str!("../../package/html_ui/Sim3X/cockpit.js");

#[test]
fn the_layout_tells_of_every_file_as_it_is() {
    let folder = tempfile::tempdir().unwrap();
    let package = write_into(folder.path()).unwrap();
    // A second time, over the first.
    assert_eq!(write_into(folder.path()).unwrap(), package);
    let read = |name: &str| fs::read_to_string(package.join(name)).unwrap();
    let layout: Value = serde_json::from_str(&read("layout.json")).unwrap();
    let content = layout["content"].as_array().unwrap();
    assert_eq!(content.len(), FILES.len());
    for file in content {
        let text = read(file["path"].as_str().unwrap());
        assert_eq!(file["size"].as_u64(), Some(text.len() as u64));
    }
    let manifest: Value = serde_json::from_str(&read("manifest.json")).unwrap();
    assert_eq!(manifest["content_type"], "MISC");
}

#[test]
fn nothing_is_written_where_there_is_no_folder() {
    let folder = tempfile::tempdir().unwrap();
    let missing = folder.path().join("Community");
    let error = write_into(&missing).unwrap_err();
    assert!(matches!(error, PackageError::NoFolder(_)), "{error}");
    assert!(!missing.exists());
}

#[test]
fn the_plugin_names_the_script_of_the_package() {
    let (_, xml) = FILES[0];
    assert!(xml.contains("coui://html_ui/Sim3X/cockpit.js"));
    assert!(xml.contains("target=\"AS1000v2_PFD\""));
    // The simulator tells each key to one of its two displays alone.
    assert!(xml.contains("coui://html_ui/Sim3X/keys.js"));
    assert!(xml.contains("target=\"AS1000v2_MFD\""));
}

#[test]
fn the_script_calls_the_panel_and_its_controls_by_their_numbers() {
    assert!(SCRIPT.contains(&format!("\"ws://127.0.0.1:{DEFAULT_PORT}/\"")));
    // A line such as `AS1000_PFD_CLR: [6, 0], // Back`.
    let keys = SCRIPT.lines().filter_map(|line| {
        let (_, rest) = line.trim().split_once(": [")?;
        let (number, rest) = rest.split_once(',')?;
        let (_, name) = rest.split_once("], // ")?;
        Some((number.parse::<u8>().unwrap(), name))
    });
    let mut worked = Vec::new();
    for (number, name) in keys {
        let control = Control::ALL.into_iter().find(|it| *it as u8 == number);
        assert_eq!(format!("{:?}", control.unwrap()), name);
        worked.push(number);
    }
    assert_eq!(worked.len(), 36);
    for control in Control::ALL {
        assert!(
            worked.contains(&(control as u8)),
            "nothing works {control:?}"
        );
    }
}

#[test]
fn the_simulator_is_asked_to_keep_no_key() {
    // It tells of a key twice that it is asked to keep: one step of a knob was two.
    let asked: Vec<_> = SCRIPT.matches("interceptKey(").collect();
    let given_up = SCRIPT.matches("interceptKey(key, false)").count();
    assert_eq!((asked.len(), given_up), (1, 1));
    // So the ones it needs too are sent to it, past the interception.
    assert!(SCRIPT.contains("if (PASSED_ON.test(key) || "));
    assert!(SCRIPT.contains("triggerKey(key, true, value0, value1, value2)"));
}

#[test]
fn the_two_scripts_call_what_they_tell_each_other_by_one_name() {
    let name = "const HEARD = \"sim3x_key\";";
    for path in ["html_ui/Sim3X/cockpit.js", "html_ui/Sim3X/keys.js"] {
        let (_, text) = FILES.into_iter().find(|(name, _)| *name == path).unwrap();
        assert!(text.contains(name), "{path}");
    }
}

//! The options, from command lines and environments people write.

use sim3x_avionics::sensed::failures::PlannedFailure;

use super::*;

fn given(arguments: &[&str], variables: &[(&str, &str)]) -> Result<Options, OptionsError> {
    let arguments = arguments.iter().map(|argument| (*argument).to_owned());
    Options::given(arguments, |wanted| {
        let found = variables.iter().find(|(name, _)| *name == wanted);
        found.map(|(_, value)| OsString::from(value))
    })
}

#[test]
fn a_percentage_or_off_sets_the_volume() {
    let set = ["", "off", "35", "35%", "250", "loud"].map(volume);
    assert_eq!(set, [1.0, 0.0, 0.35, 0.35, 1.0, 1.0]);
}

#[test]
fn a_plain_start_is_heard_and_shown_to_this_computer_alone() {
    let options = given(&["--weather", "vfr"], &[]).unwrap();
    let address = options.link.unwrap();
    assert_eq!(address.to_string(), "127.0.0.1:46420");
    assert_eq!(options.volume, 1.0);
    assert_eq!(options.failures, []);
}

#[test]
fn the_panel_is_kept_to_its_window_or_opened_to_the_network() {
    for (arguments, link) in [(&["--no-panel-bridge"][..], ""), (&[], "off")] {
        let options = given(arguments, &[(LINK, link)]).unwrap();
        assert_eq!(options.link, None);
    }
    let elsewhere = given(&[], &[(LINK, "127.0.0.1:5000")]).unwrap();
    assert_eq!(elsewhere.link.unwrap().to_string(), "127.0.0.1:5000");
    let network = given(&[], &[(LINK, "0.0.0.0:46420")]).unwrap();
    assert!(network.link.unwrap().ip().is_unspecified());
    // A slip of the pen does not open the panel to the whole network.
    let wrong = given(&[], &[(LINK, "127.0.0.1")]).unwrap_err();
    assert!(wrong.to_string().contains("127.0.0.1"), "{wrong}");
}

#[test]
fn a_folder_keeps_the_memory_and_off_keeps_nothing() {
    let keeps = |folder| given(&[], &[(FOLDER, folder)]).unwrap().keeps;
    assert_eq!(keeps("off"), Keeps::Nothing);
    assert_eq!(keeps("/tmp/unit"), Keeps::In(PathBuf::from("/tmp/unit")));
}

#[test]
fn directories_a_person_names_come_first() {
    let folder = tempfile::tempdir().unwrap();
    let named = std::env::join_paths([folder.path(), &folder.path().join("none")]).unwrap();
    let options = given(&[], &[(DATA, named.to_str().unwrap())]).unwrap();
    assert_eq!(options.data.first().unwrap(), folder.path());
    assert!(options.data.iter().all(|directory| directory.is_dir()));
}

#[test]
fn faults_are_given_by_name_and_for_later() {
    let options = given(&["--fault", "gps@90", "--fault=standby"], &[]).unwrap();
    let planned = |name, after_s| PlannedFailure {
        failure: Failure::named(name).unwrap(),
        after_s,
    };
    assert_eq!(
        options.failures,
        [planned("gps", 90.0), planned("standby", 0.0)]
    );
    for (written, wrong) in [
        ("wings", "--fault wings: no failure is called \"wings\"."),
        (
            "gps@soon",
            "--fault gps@soon: \"soon\" is no number of seconds.",
        ),
    ] {
        let told = given(&["--fault", written], &[]).unwrap_err().to_string();
        assert!(told.starts_with(wrong), "{told}");
        assert!(told.ends_with(&Failure::manual()), "it lists what can fail");
    }
    let nothing = given(&["--fault"], &[]).unwrap_err();
    assert_eq!(nothing, OptionsError::FaultWithoutName);
    assert!(nothing.to_string().ends_with(&Failure::manual()));
}

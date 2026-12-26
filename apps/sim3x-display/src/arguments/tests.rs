//! The command line as a user types it.

use super::*;
use sim3x_avionics::sensed::failures::Failure;

fn found(words: &str) -> Result<Arguments, clap::Error> {
    let words = std::iter::once("sim3x-display").chain(words.split_whitespace());
    Ok(Arguments::of(&command().try_get_matches_from(words)?))
}

#[test]
fn a_fault_is_named_with_its_moment() {
    command().debug_assert();
    assert_eq!(found("").unwrap(), Arguments::default());
    let failures = found("--fault terrain --fault adahrs@30").unwrap().failures;
    let expected = [(Failure::Terrain, 0.0), (Failure::Adahrs, 30.0)];
    let read: Vec<_> = failures.iter().map(|p| (p.failure, p.after_s)).collect();
    assert_eq!(read, expected);
    assert!(found("--fault wing").is_err() && found("--fault gps@soon").is_err());
}

#[test]
fn the_other_aircraft_is_asked_for_by_name() {
    let glide = found("--emergency-glide").unwrap();
    assert!(glide.emergency_glide && glide.demonstrate());
    let none = found("").unwrap();
    assert!(!none.emergency_glide && !none.demonstrate());
    assert!(found("--fault gps").unwrap().demonstrate());
}

#[test]
fn the_help_lists_every_fault() {
    let help = command().render_long_help().to_string();
    for listed in Failure::all() {
        assert!(help.contains(listed.name), "{}", listed.name);
        assert!(help.contains(listed.title), "{}", listed.title);
    }
}

#[test]
fn the_cockpit_is_where_the_plugin_looks() {
    assert_eq!(found("").unwrap().cockpit, None);
    let address = found("--cockpit").unwrap().cockpit.unwrap();
    assert!(address.ip().is_loopback());
    assert_eq!(address.port(), sim3x_cockpit::DEFAULT_PORT);
    let other = found("--cockpit 127.0.0.1:5000 --emergency-glide").unwrap();
    assert_eq!(other.cockpit.unwrap().port(), 5_000);
    assert!(other.demonstrate());
    assert!(found("--cockpit here").is_err());
    assert!(!other.opaque && found("--cockpit --opaque").unwrap().opaque);
    assert!(found("--opaque").is_err());
}

#[test]
fn a_simulator_is_named_with_or_without_its_port() {
    assert_eq!(found("").unwrap().simulator, None);
    let named = |words| found(words).unwrap().simulator.unwrap().to_string();
    let port = sim_glass_link::DEFAULT_PORT;
    let own = named("--simulator 127.0.0.1");
    assert_eq!(own, format!("127.0.0.1:{port}"));
    assert_eq!(named("--simulator 127.0.0.1:46421"), "127.0.0.1:46421");
    assert_eq!(named("--simulator [::1]:46421"), "[::1]:46421");
    assert!(found("--simulator here").is_err() && found("--simulator").is_err());
    assert!(found("--simulator 127.0.0.1 --fault gps").is_err());
    assert!(found("--simulator 127.0.0.1 --cockpit").is_ok());
}

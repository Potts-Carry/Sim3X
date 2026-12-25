//! Simulate with the flight decks of this repository in its aircraft. Everything else is as
//! in its own program.

use sim3x_simulate::Options;
use simulate_app::Equipment;

/// The flight decks. An aeroplane has the first of them that knows its livery, and one that
/// none knows keeps the instruments it comes with.
fn flight_decks(sim3x: Options) -> Equipment {
    sim3x_simulate::install(Equipment::default(), sim3x)
}

#[cfg(not(target_arch = "wasm32"))]
fn main() -> std::process::ExitCode {
    use std::io::Write;

    let arguments = std::env::args().skip(1);
    match Options::given(arguments, |name| std::env::var_os(name)) {
        Ok(options) => simulate_app::run(flight_decks(options)),
        Err(error) => {
            writeln!(std::io::stderr(), "simulate-sim3x: {error}").ok();
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn main() {
    simulate_app::run(flight_decks(Options::of_a_page()));
}

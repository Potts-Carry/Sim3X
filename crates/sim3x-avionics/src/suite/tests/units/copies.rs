//! A copy made in the middle, between a command and the step after it.

use super::*;

/// How a copy is made.
type Copying = fn(&Suite) -> Suite;

fn fails(flier: &mut Flier, name: &str, on: bool) {
    assert!(flier.failures.switch(name, on), "{name}");
}

/// What happens to the units, a second apart.
const STORY: [fn(&mut Flier); 12] = [
    |flier| {
        let standby = RadioCommand::Standby(TunerId::Com(0), 124_700);
        assert_eq!(ask(flier, standby), Ok(()));
        assert_eq!(ask(flier, RadioCommand::Ident), Ok(()));
    },
    |flier| fails(flier, "navigator-link", true),
    |flier| {
        let offered = plan(offer(flier));
        assert_eq!(flier.ask(offered), Ok(()));
    },
    |flier| assert_eq!(flier.ask(plan(insert("DELTA", 12.0))), Ok(())),
    |flier| fails(flier, "transponder-link", true),
    |flier| {
        fails(flier, "radio2-link", true);
        assert_eq!(ask(flier, RadioCommand::Swap(TunerId::Nav(0))), Ok(()));
    },
    |flier| fails(flier, "navigator-link", false),
    |flier| fails(flier, "transponder-link", false),
    |flier| assert_eq!(ask(flier, RadioCommand::Code(0o4321)), Ok(())),
    |flier| fails(flier, "radio2-link", false),
    |_| {},
    |_| {},
];

/// Flies the story and gives the avionics after each second, as they are written. After what
/// happens at `place`, a copy takes the place of the avionics.
fn written(place: usize, copying: Copying) -> Vec<Vec<u8>> {
    let mut flier = Flier::touring();
    let story = STORY.iter().enumerate();
    story
        .map(|(index, happens)| {
            happens(&mut flier);
            if index == place {
                flier.suite = copying(&flier.suite);
            }
            flier.fly(1.0);
            postcard::to_allocvec(&flier.suite).unwrap()
        })
        .collect()
}

#[test]
fn a_copy_goes_on_as_the_original_does() {
    let original = written(STORY.len(), Suite::clone);
    let after = |index: usize| -> Suite { postcard::from_bytes(&original[index]).unwrap() };
    // The story is about what it says: a plan waits at the display, and goes to the navigator
    // together with the changed one.
    let [lost, back] = [after(4).fms, after(11).fms];
    assert_eq!(lost.steering, Steering::Reverted);
    assert!(lost.received.is_some() && lost.navigator.flown.plan.legs.len() == 2);
    assert_eq!(back.steering, Steering::External);
    assert!(back.navigator.received.is_some() && back.plan.legs.len() == 3);
    let copyings: [(&str, Copying); 2] = [
        ("cloned", Suite::clone),
        ("written and read", |suite| {
            let bytes = postcard::to_allocvec(suite).unwrap();
            postcard::from_bytes(&bytes).unwrap()
        }),
    ];
    for (how, copying) in copyings {
        for place in 0..STORY.len() {
            let copy = written(place, copying);
            let differs = copy.iter().zip(&original).position(|(a, b)| a != b);
            assert_eq!(differs, None, "{how} after {place}");
        }
    }
}

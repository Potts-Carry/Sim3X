use super::*;

fn picture(shade: u8) -> Next {
    Next::Picture(Arc::new(vec![shade; 8]))
}

/// The picture that goes to the page, and the one it is told the changes from.
fn goes(sent: &mut Sent, next: Next, came_back: bool, now: Instant) -> Option<[Vec<u8>; 2]> {
    match sent.page_next(next, came_back, now) {
        (Next::Picture(rgba), before) => Some([rgba.to_vec(), before.to_vec()]),
        _ => None,
    }
}

#[test]
fn a_page_is_told_the_changes_and_now_and_then_all() {
    let mut sent = Sent::default();
    let begun = Instant::now();
    let [one, two, three] = [1, 2, 3].map(|shade| vec![shade; 8]);
    let whole = Vec::new();
    let first = goes(&mut sent, picture(1), false, begun);
    assert_eq!(first, Some([one.clone(), whole.clone()]));
    let soon = begun + WHOLE / 2;
    let second = goes(&mut sent, picture(2), false, soon);
    assert_eq!(second, Some([two.clone(), one]));
    // A picture that stands still is not sent again before it is time.
    assert_eq!(goes(&mut sent, Next::Same, false, soon), None);
    let late = begun + WHOLE;
    let third = goes(&mut sent, picture(3), false, late);
    assert_eq!(third, Some([three.clone(), whole.clone()]));
    let still = goes(&mut sent, Next::Same, false, late + WHOLE);
    assert_eq!(still, Some([three, whole]));
}

#[test]
fn a_page_that_comes_back_is_sent_all() {
    let mut sent = Sent::default();
    let now = Instant::now();
    goes(&mut sent, picture(1), false, now);
    let all = Some([vec![1; 8], Vec::new()]);
    assert_eq!(goes(&mut sent, Next::Same, true, now), all);
    let all = Some([vec![2; 8], Vec::new()]);
    assert_eq!(goes(&mut sent, picture(2), true, now), all);
    // Nothing is shown of what it was sent while it is dark.
    assert_eq!(goes(&mut sent, Next::Dark, true, now + WHOLE), None);
}

#[test]
fn a_page_was_away_if_it_said_nothing_for_long() {
    let mut outbox = Outbox::default();
    let begun = Instant::now();
    outbox.note_here(begun);
    outbox.note_here(begun + AWAY);
    assert!(!outbox.came_back);
    outbox.note_here(begun + AWAY * 3);
    assert!(outbox.came_back);
    // It stays so until it has been sent something.
    outbox.note_here(begun + AWAY * 3);
    assert!(outbox.came_back);
}

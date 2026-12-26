use super::*;

#[test]
fn an_exchange_there_and_back_leaves_a_pair_as_it_was() {
    let mut pair = Pair {
        active: 1,
        standby: 2,
    };
    pair.exchange();
    assert_eq!((pair.active, pair.standby), (2, 1));
    pair.exchange();
    assert_eq!((pair.active, pair.standby), (1, 2));
}

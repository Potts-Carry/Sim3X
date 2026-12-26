//! What is left to chance, the same every time.

/// A number from zero to one that `of` decides: what looks random and is not, so that a
/// flight that is flown again meets the same.
#[must_use]
pub fn chance(of: &[i64]) -> f64 {
    /// The steps of the splitmix generator (Steele, Lea and Flood, 2014).
    const STEP: u64 = 0x9e37_79b9_7f4a_7c15;
    let mixed = of.iter().fold(STEP, |mixed, part| {
        let mut next = (mixed ^ part.cast_unsigned()).wrapping_add(STEP);
        next = (next ^ (next >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        next = (next ^ (next >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        next ^ (next >> 31)
    });
    // As many bits as a fraction holds.
    (mixed >> 11) as f64 / (1_u64 << 53) as f64
}

/// The number an identifier is for [`chance`].
#[must_use]
pub fn number(ident: &str) -> i64 {
    ident.bytes().fold(0, |number: i64, letter| {
        number.wrapping_mul(256).wrapping_add(i64::from(letter))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_the_same_every_time_and_spread_evenly() {
        assert_eq!(chance(&[4, 7]), chance(&[4, 7]));
        assert_ne!(chance(&[4, 7]), chance(&[7, 4]));
        assert_ne!(number("KDOV"), number("KVOD"));
        let numbers: Vec<f64> = (0..10_000).map(|n| chance(&[n])).collect();
        for tenth in 0..10 {
            let within = |number: &&f64| (**number * 10.0) as i32 == tenth;
            let count = numbers.iter().filter(within).count();
            assert!((900..1_100).contains(&count), "{count} in {tenth}");
        }
    }
}

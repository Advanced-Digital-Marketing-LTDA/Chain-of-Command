use proptest::prelude::*;
use simulation::SeededRandom;

#[test]
fn matches_the_published_splitmix64_sequence() {
    let mut random = SeededRandom::new(1234567);
    let numbers: Vec<u64> = (0..5).map(|_| random.next_u64()).collect();
    assert_eq!(
        numbers,
        [
            6457827717110365317,
            3203168211198807973,
            9817491932198370423,
            4593380528125082431,
            16408922859458223821,
        ]
    );
}

#[test]
fn unit_numbers_spread_evenly() {
    let mut random = SeededRandom::new(7);
    let mut tenths = [0; 10];
    for _ in 0..10_000 {
        tenths[(random.unit() * 10.0) as usize] += 1;
    }
    assert!(
        tenths.iter().all(|count| (850..1150).contains(count)),
        "{tenths:?}"
    );
}

#[test]
fn whole_numbers_reach_both_ends() {
    let mut random = SeededRandom::new(7);
    let numbers: Vec<u64> = (0..200).map(|_| random.whole_between(3, 6)).collect();
    assert_eq!(numbers.iter().min(), Some(&3));
    assert_eq!(numbers.iter().max(), Some(&6));
}

proptest! {
    #[test]
    fn unit_stays_below_one(seed: u64) {
        prop_assert!((0.0..1.0).contains(&SeededRandom::new(seed).unit()));
    }

    #[test]
    fn a_chance_happens_when_the_number_is_below_it(seed: u64) {
        let random = SeededRandom::new(seed);
        let number = random.clone().unit();
        prop_assert!(!random.clone().chance(number));
        prop_assert!(random.clone().chance(number + 0.001));
    }

    #[test]
    fn between_stays_in_range(seed: u64, low in -1000.0f32..1000.0, span in 0.0f32..1000.0) {
        let number = SeededRandom::new(seed).between(low, low + span);
        prop_assert!((low..=low + span).contains(&number));
    }
}

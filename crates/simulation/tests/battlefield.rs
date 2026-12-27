use proptest::prelude::*;
use simulation::Battlefield;

proptest! {
    #[test]
    fn same_seed_gives_the_same_battlefield(seed: u64) {
        prop_assert_eq!(Battlefield::generate(seed), Battlefield::generate(seed));
    }

    #[test]
    fn different_seeds_give_different_battlefields(seed: u64) {
        prop_assert_ne!(Battlefield::generate(seed), Battlefield::generate(seed.wrapping_add(1)));
    }

    #[test]
    fn trees_stay_on_the_battlefield_and_out_of_the_field(seed: u64) {
        let edge = Battlefield::SIDE / 2.0;
        for tree in Battlefield::generate(seed).trees() {
            prop_assert!(tree.x.abs() < edge && tree.z.abs() < edge);
            prop_assert!(tree.z.abs() > Battlefield::FIELD_WIDTH / 2.0);
            prop_assert!(Battlefield::TREE_HEIGHTS.contains(&tree.height));
        }
    }

    #[test]
    fn trees_stand_at_least_a_metre_apart(seed: u64) {
        let battlefield = Battlefield::generate(seed);
        let trees = battlefield.trees();
        for (index, a) in trees.iter().enumerate() {
            for b in &trees[index + 1..] {
                let distance = (a.x - b.x).hypot(a.z - b.z);
                prop_assert!(distance > 0.999);
            }
        }
    }

    #[test]
    fn both_sides_are_wooded_to_the_edges(seed: u64) {
        let battlefield = Battlefield::generate(seed);
        let trees = battlefield.trees();
        let near_edge = Battlefield::SIDE / 2.0 - 12.0;
        prop_assert!(trees.iter().any(|tree| tree.x < -near_edge));
        prop_assert!(trees.iter().any(|tree| tree.x > near_edge));
        prop_assert!(trees.iter().any(|tree| tree.z < -near_edge));
        prop_assert!(trees.iter().any(|tree| tree.z > near_edge));
        prop_assert!((650..1050).contains(&trees.len()), "{} trees", trees.len());
    }
}

#[test]
fn the_tallest_tree_is_allowed() {
    // Rounding makes one tree here exactly the tallest height.
    let battlefield = Battlefield::generate(9_884_278_239_797_641_875);
    let trees = battlefield.trees();
    assert!(trees.iter().any(|tree| tree.height == 11.0));
    assert!(
        trees
            .iter()
            .all(|tree| Battlefield::TREE_HEIGHTS.contains(&tree.height))
    );
}

#[test]
fn no_tree_stands_in_the_trench() {
    let [front, rear] = simulation::Works::trench();
    let mut behind = 0;
    for seed in 0..50 {
        for tree in Battlefield::generate(seed).trees() {
            let along = (front.x - 1.0..=rear.x + 1.0).contains(&tree.x);
            assert!(!(along && (front.z - 1.0..=rear.z + 1.0).contains(&tree.z)));
            behind += usize::from(along && (rear.z + 1.0..rear.z + 3.0).contains(&tree.z));
        }
    }
    assert!(behind > 100, "{behind}");
}

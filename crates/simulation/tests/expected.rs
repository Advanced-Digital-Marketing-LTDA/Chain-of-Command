//! Every link that the rules promise is on a list. Whatever happens has to happen for a reason on it.

#[path = "common/battles.rs"]
mod battles;

use std::collections::BTreeMap;
use std::fmt::Write;
use std::fs;

use battles::Led::{
    ByAGeneral, ByAPlatoonLeader, ByASquadLeader, ByNobody, BySoldier, InACorps, InAnArmy,
    OnTheIsthmus,
};
use proptest::prelude::*;
use simulation::{Expected, Status, Times, Trace, expected, followed, unexpected};

const LIST: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/expected-links.md");

fn all_links_in(traces: &[Trace]) -> Vec<Times> {
    let mut all = vec![Times::default(); expected().len()];
    for trace in traces {
        for (all, times) in all.iter_mut().zip(followed(trace)) {
            *all = all.and(times);
        }
    }
    all
}

fn told(link: &Expected) -> String {
    let (from, to) = (link.from.name(), link.to.name());
    format!("| {from}: {} | {to}: {} |", link.cause, link.effect)
}

/// Nothing has happened without a cause, or because of something that isn't on the list.
fn nothing_is_unexpected(traces: &[Trace]) {
    let mut found = BTreeMap::new();
    for trace in traces {
        for (_, event) in unexpected(trace) {
            let causes = event.causes.iter().filter_map(|id| trace.known(*id));
            let causes: Vec<String> = causes
                .map(|it| format!("{:?} {:?}", it.who, it.what))
                .collect();
            let kind = format!("{:?}", event.what);
            let kind = kind.split(['(', ' ']).next().unwrap_or_default().to_owned();
            let example = format!("{:?} {:?} because of {causes:?}", event.who, event.what);
            found.entry(kind).or_insert(example);
        }
    }
    assert!(
        found.is_empty(),
        "fix these or put them on the list: {found:#?}"
    );
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 1, max_shrink_iters: 0, ..Default::default() })]

    /// Whoever leads a battle, nothing happens in it for a reason that the rules don't know.
    #[test]
    fn whatever_happens_was_expected(seed in 0..1_000_000_u64) {
        let seeds = seed..;
        let led = [
            ByASquadLeader(1),
            ByAPlatoonLeader(1),
            BySoldier(2),
            ByNobody(5),
            ByNobody(5),
            ByAGeneral(4),
            ByAGeneral(4),
            OnTheIsthmus(1),
            InACorps(1),
            InAnArmy(1),
        ];
        let battles: Vec<_> = led.into_iter().zip(seeds).collect();
        nothing_is_unexpected(&battles::play(&battles));
    }
}

#[test]
fn every_link_is_in_the_docs() {
    let list = fs::read_to_string(LIST).expect("the list is there");
    for link in expected() {
        let told = told(link);
        assert!(list.contains(&told), "write the list again: {told}");
    }
}

/// Plays 37 battles and writes how every link has done.
#[test]
#[ignore = "takes four minutes, and writes the list in the docs"]
fn writes_the_list() {
    let mut battles = vec![(OnTheIsthmus(2), 1), (OnTheIsthmus(2), 2)];
    battles.extend([(InACorps(3), 1), (InACorps(3), 2)]);
    battles.extend([(InAnArmy(3), 1), (InAnArmy(3), 2)]);
    battles.extend((0..7).map(|seed| (ByAPlatoonLeader(2), seed)));
    battles.extend((0..6).map(|seed| (ByASquadLeader(2), seed)));
    battles.extend((0..3).map(|seed| (BySoldier(2), seed)));
    battles.extend((0..9).map(|seed| (ByNobody(12), seed)));
    battles.extend((0..6).map(|seed| (ByAGeneral(8), seed)));
    let traces = battles::play(&battles);
    let all = all_links_in(&traces);

    let count = |status| all.iter().filter(|it| it.status() == status).count();
    let mut list = format!(
        "# Every link between the levels\n\n\
         What should lead to what, and whether it has in {} battles. The \"times\" say how often something \
         came of the cause, out of how often it happened. The rules are in \
         [causes and effects](causes.md#every-expected-link).\n\n\
         This file is written by \
         `cargo test --release -p simulation --test expected -- --ignored`.\n",
        battles.len()
    );
    for (status, about) in [
        (
            Status::WithoutEffect,
            "The cause happened, but nothing came of it.",
        ),
        (
            Status::NeverHappened,
            "The cause didn't happen in any of these battles.",
        ),
        (Status::Working, "Something came of it at least once."),
    ] {
        let name = status.name();
        let name = name[..1].to_uppercase() + &name[1..];
        write!(list, "\n## {name}: {}\n\n{about}\n\n", count(status)).unwrap();
        list += "| What happens | What should come of it | Times |\n| --- | --- | --- |\n";
        for (link, times) in expected().iter().zip(&all) {
            if times.status() == status {
                let Times { causes, led_on } = times;
                writeln!(list, "{} {led_on} of {causes} |", told(link)).unwrap();
            }
        }
    }
    fs::write(LIST, list).unwrap();
    nothing_is_unexpected(&traces);
}

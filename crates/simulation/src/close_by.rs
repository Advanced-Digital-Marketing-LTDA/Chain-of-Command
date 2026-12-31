//! Which Soviets the player already knows to be close by.

use serde::{Deserialize, Serialize};

use crate::war::steps_in;

/// Soviets whom anyone sees this close to the player are worth stopping for, in metres.
pub(crate) const CLOSE_BY: f32 = 300.0;
/// Whoever has been gone for longer than this comes as a surprise again.
const REMEMBERED_FOR: u64 = steps_in(10 * 60);

/// Those who come within this time of the last news belong to it.
const ONE_ARRIVAL: u64 = steps_in(2 * 60);

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct CloseBy {
    /// The groups that are or were close by, and when each of them last was.
    groups: Vec<(usize, u64)>,
    /// When the player last heard of a new one.
    news_at: Option<u64>,
}

impl CloseBy {
    /// These groups are close by now. Returns whether the player should hear of a new one.
    pub(crate) fn are(&mut self, groups: &[usize], now: u64) -> bool {
        let all = &mut self.groups;
        all.retain(|(_, last)| now - last <= REMEMBERED_FOR);
        let known: Vec<usize> = all.iter().map(|(group, _)| *group).collect();
        all.retain(|(group, _)| !groups.contains(group));
        all.extend(groups.iter().map(|group| (*group, now)));
        let is_new = groups.iter().any(|group| !known.contains(group));
        let is_news = is_new && self.news_at.is_none_or(|at| now - at > ONE_ARRIVAL);
        if is_news {
            self.news_at = Some(now);
        }
        is_news
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use proptest::prelude::*;

    use super::*;

    /// Who is close by from one time to the next, and how long it is until then. Often that is exactly at
    /// one of the limits.
    fn days() -> impl Strategy<Value = Vec<(BTreeSet<usize>, u64)>> {
        let passes = prop_oneof![
            prop::sample::select(vec![0, 1, ONE_ARRIVAL, REMEMBERED_FOR]),
            prop::sample::select(vec![ONE_ARRIVAL + 1, REMEMBERED_FOR + 1]),
            0..2 * REMEMBERED_FOR,
        ];
        prop::collection::vec(
            (prop::collection::btree_set(0..5_usize, 0..4), passes),
            1..20,
        )
    }

    proptest! {
        #[test]
        fn only_soviets_who_are_new_here_are_news(days in days(), first in 0..1_000_u64) {
            let mut close_by = CloseBy::default();
            let (mut now, mut before, mut last_news) = (first, Vec::<(u64, BTreeSet<usize>)>::new(), None);
            for (groups, passes) in days {
                now += passes;
                let was_here = |group: &usize| {
                    before.iter().any(|(at, groups)| now - at <= REMEMBERED_FOR && groups.contains(group))
                };
                let has_a_new_one = !groups.iter().all(was_here);
                let comes_with_the_last = last_news.is_some_and(|at| now - at <= ONE_ARRIVAL);
                let in_another_order: Vec<usize> = groups.iter().rev().copied().collect();
                let mut other = close_by.clone();
                let is_news = close_by.are(&Vec::from_iter(groups.iter().copied()), now);
                prop_assert_eq!(is_news, has_a_new_one && !comes_with_the_last);
                prop_assert_eq!(other.are(&in_another_order, now), is_news);
                // Hearing the same again tells nothing new.
                prop_assert!(!close_by.clone().are(&in_another_order, now));
                if is_news {
                    last_news = Some(now);
                }
                before.push((now, groups));
            }
        }
    }
}

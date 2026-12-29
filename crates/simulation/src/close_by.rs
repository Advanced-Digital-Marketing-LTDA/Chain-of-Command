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
    use super::*;

    #[test]
    fn only_soviets_who_are_new_here_are_news() {
        let mut close_by = CloseBy::default();
        assert!(!close_by.are(&[], 5));
        assert!(close_by.are(&[3], 10));
        assert!(!close_by.are(&[3], 20));
        // The next ones come with them, and those after them don't.
        assert!(!close_by.are(&[3, 5], 10 + ONE_ARRIVAL));
        let later = 11 + ONE_ARRIVAL;
        assert!(!close_by.are(&[3, 5], later) && close_by.are(&[3, 4], later));
        assert!(!close_by.are(&[4], later + 10));
        // One of them has been gone for a moment, and then for long enough to be forgotten.
        assert!(!close_by.are(&[3], later + REMEMBERED_FOR));
        assert!(close_by.are(&[4], later + 11 + REMEMBERED_FOR));
        assert!(!close_by.are(&[3], later + 2 * REMEMBERED_FOR));
    }
}

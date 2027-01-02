use serde::{Deserialize, Serialize};

/// Over how many midnights the men lost on a day are replaced.
const NIGHTS: usize = 4;

/// Men on their way to replace those who were lost. Every day's losses come back in equal parts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Replacements {
    /// What each of the last days cost, the newest first.
    lost: [usize; NIGHTS],
    /// Those who came for nobody yet, because everyone who needed them was fighting.
    waiting: usize,
    /// How many men the railway crews of the division still lack, as of this hour.
    crews_lack: usize,
}

impl Replacements {
    /// How many come tonight, after a day that cost this many. Those whose way is cut don't come later.
    pub fn tonight(&mut self, lost_today: usize, supply: f32) -> usize {
        self.lost.rotate_right(1);
        self.lost[0] = lost_today;
        let due: usize = (self.lost.iter().enumerate())
            .map(|(nights, lost)| lost * (nights + 1) / NIGHTS - lost * nights / NIGHTS)
            .sum();
        std::mem::take(&mut self.waiting) + (due as f32 * supply).round() as usize
    }

    /// Those above send this many tonight, and nobody comes for the lost by themselves.
    pub fn those_sent(&mut self) -> usize {
        std::mem::take(&mut self.waiting)
    }

    /// At most this many of those who wait go somewhere else. Returns how many do.
    pub fn leave(&mut self, men: usize) -> usize {
        let gone = men.min(self.waiting);
        self.waiting -= gone;
        gone
    }

    pub fn waiting(&self) -> usize {
        self.waiting
    }

    pub fn wait(&mut self, men: usize) {
        self.waiting += men;
    }

    /// The railway crews take theirs of those who wait, and the division asks for the rest of them.
    pub fn go_to_crews(&mut self, lack: usize) -> usize {
        let men = self.leave(lack);
        self.crews_lack = lack - men;
        men
    }

    pub fn crews_lack(&self) -> usize {
        self.crews_lack
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    #[test]
    fn a_loss_comes_back_evenly_over_four_nights() {
        let mut replacements = Replacements::default();
        let nights = [100, 0, 0, 0, 0].map(|lost| replacements.tonight(lost, 1.0));
        assert_eq!(nights, [25, 25, 25, 25, 0]);
        let nights = [40, 80, 0, 0, 0, 0].map(|lost| replacements.tonight(lost, 1.0));
        assert_eq!(nights, [10, 30, 30, 30, 20, 0]);
        let nights = [100, 0, 0, 0].map(|lost| replacements.tonight(lost, 0.4));
        assert_eq!(nights, [10; 4]);
        assert_eq!(replacements.tonight(100, 0.0), 0);
    }

    #[test]
    fn whoever_finds_no_room_comes_the_next_night() {
        let mut replacements = Replacements::default();
        replacements.wait(7);
        assert_eq!([0, 0].map(|lost| replacements.tonight(lost, 0.0)), [7, 0]);
    }

    proptest! {
        #[test]
        fn everyone_is_replaced_in_the_end(days in prop::collection::vec(0..900_usize, 1..12)) {
            let mut replacements = Replacements::default();
            let all: usize = days.iter().sum();
            let came: usize = days.into_iter().chain([0; 3])
                .map(|lost| replacements.tonight(lost, 1.0))
                .sum();
            prop_assert_eq!(came, all);
        }
    }
}

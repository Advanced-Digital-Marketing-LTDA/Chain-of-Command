use std::fmt;

use serde::{Deserialize, Serialize};

use crate::Front;

/// Raise this whenever a change to the War makes older saves unreadable.
const VERSION: u32 = 62;

#[derive(Serialize)]
struct SaveRef<'a> {
    version: u32,
    #[serde(flatten)]
    rules: Rules,
    part_of_step: f64,
    war: &'a Front,
}

/// Which War this is, and what the player chose at its start.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Rules {
    /// The number that the War was started with, which tells its saves from those of others.
    pub seed: u64,
    /// Whether the player can go back to an earlier save. Otherwise death is permanent.
    pub reloads: bool,
}

#[derive(Deserialize)]
struct Header {
    version: u32,
}

#[derive(Deserialize)]
struct Save {
    #[serde(flatten)]
    rules: Rules,
    part_of_step: f64,
    war: Front,
}

#[derive(Debug)]
pub enum SaveError {
    WrongVersion(u32),
    Unreadable(serde_json::Error),
}

impl fmt::Display for SaveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WrongVersion(version) => write!(
                f,
                "It was made by a different version of the game (save version {version}, this game reads {VERSION})."
            ),
            Self::Unreadable(error) => write!(f, "The save is damaged ({error})."),
        }
    }
}

impl std::error::Error for SaveError {}

impl From<serde_json::Error> for SaveError {
    fn from(error: serde_json::Error) -> Self {
        Self::Unreadable(error)
    }
}

/// `part_of_step` is how far the War is into its next step, so that everyone is drawn where they were.
pub(crate) fn write(rules: Rules, part_of_step: f64, war: &Front) -> String {
    let save = SaveRef {
        version: VERSION,
        rules,
        part_of_step,
        war,
    };
    serde_json::to_string(&save).expect("a War holds only plain values")
}

pub(crate) fn read(text: &str) -> Result<(Rules, f64, Front), SaveError> {
    has_this_version(text)?;
    let save: Save = serde_json::from_str(text)?;
    Ok((save.rules, save.part_of_step, save.war))
}

/// The number that the War in this save was started with.
pub(crate) fn seed_of(text: &str) -> Result<u64, SaveError> {
    has_this_version(text)?;
    let rules: Rules = serde_json::from_str(text)?;
    Ok(rules.seed)
}

fn has_this_version(text: &str) -> Result<(), SaveError> {
    let header: Header = serde_json::from_str(text)?;
    if header.version == VERSION {
        Ok(())
    } else {
        Err(SaveError::WrongVersion(header.version))
    }
}

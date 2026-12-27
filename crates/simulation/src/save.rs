use std::fmt;

use serde::{Deserialize, Serialize};

use crate::session::Played;

/// Raise this whenever a change to the War makes older saves unreadable.
const VERSION: u32 = 11;

#[derive(Serialize)]
struct SaveRef<'a> {
    version: u32,
    war: &'a Played,
}

#[derive(Deserialize)]
struct Header {
    version: u32,
}

#[derive(Deserialize)]
struct Save {
    war: Played,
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

pub(crate) fn write(war: &Played) -> String {
    let version = VERSION;
    serde_json::to_string(&SaveRef { version, war }).expect("a War holds only plain values")
}

pub(crate) fn read(text: &str) -> Result<Played, SaveError> {
    let header: Header = serde_json::from_str(text)?;
    if header.version != VERSION {
        return Err(SaveError::WrongVersion(header.version));
    }
    let save: Save = serde_json::from_str(text)?;
    Ok(save.war)
}

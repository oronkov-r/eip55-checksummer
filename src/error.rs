//! The single error type returned by the public API.

use std::error::Error;
use std::fmt;

/// Everything that can go wrong while reading a hex address.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AddressError {
    /// The argument was empty or only whitespace.
    Empty,
    /// The argument did not start with `0x` or `0X`.
    MissingPrefix,
    /// The body after the prefix was not exactly forty characters.
    BadLength { found: usize },
    /// A character outside `0-9a-fA-F` appeared in the body.
    BadCharacter { position: usize, ch: char },
}

impl fmt::Display for AddressError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AddressError::Empty => write!(f, "address is empty"),
            AddressError::MissingPrefix => write!(f, "address must start with 0x"),
            AddressError::BadLength { found } => {
                write!(f, "address body must be 40 hex characters, found {found}")
            }
            AddressError::BadCharacter { position, ch } => {
                write!(f, "unexpected character {ch:?} at body position {position}")
            }
        }
    }
}

impl Error for AddressError {}

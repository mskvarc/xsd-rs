//! What can go wrong in a run.

use std::{error::Error, fmt, io};

/// Why a cost has no number.
#[derive(Debug)]
pub(crate) enum Failure {
    /// The call refuses a literal of its input, for this reason.
    Refused(String),
    /// The program that runs one row did not start.
    NotStarted(io::Error),
    /// The program that runs one row failed, with this message.
    Stopped(String),
    /// The program that runs one row gave no number.
    NoReading,
    /// There is no row with this number.
    NoRow,
}

impl From<io::Error> for Failure {
    fn from(error: io::Error) -> Failure {
        Failure::NotStarted(error)
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Failure::Refused(reason) => write!(f, "a literal of the input is refused: {reason}"),
            Failure::NotStarted(error) => write!(f, "the measuring process did not start: {error}"),
            Failure::Stopped(message) => write!(f, "the measuring process failed: {message}"),
            Failure::NoReading => f.write_str("the measuring process printed no count"),
            Failure::NoRow => f.write_str("no row has this number"),
        }
    }
}

impl Error for Failure {}

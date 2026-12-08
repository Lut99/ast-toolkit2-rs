//  MACROS.rs
//    by Lut99
//
//  Description:
//!   Defines formatters, errors and other (public) stuff referred to in
//!   macros.
//

// Modules
mod convert_error;
mod cut_error;
pub mod dyn_error;
pub mod parse;
pub mod seqs;
mod try_as_error;

// (Re-)Exports
use std::sync::LazyLock;

pub use convert_error::ConvertError;
pub use cut_error::CutError;
pub use dyn_error::DynError;
pub use regex::bytes::{Match, Regex};
pub use try_as_error::TryAsError;


/***** GLOBALS *****/
/// A special regular expression that is used, by default, to match whitespace.
///
/// Regex: `^\s`.
#[cfg(feature = "regex-unicode")]
pub static WHITESPACE_REGEX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s+").unwrap());
#[cfg(not(feature = "regex-unicode"))]
pub static WHITESPACE_REGEX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[[:space:]]+").unwrap());

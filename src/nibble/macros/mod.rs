//  MACROS.rs
//    by Lut99
//
//  Description:
//!   Defines formatters, errors and other (public) stuff referred to in
//!   macros.
//

// Modules
mod assert;
mod cut_error;
pub mod dyn_error;
pub mod parse;
pub mod seqs;
mod term_formatter;
mod try_as_error;
mod utils;

// Exports
pub use assert::assert_infallible;
pub use cut_error::CutError;
pub use dyn_error::DynError;
pub use term_formatter::TermFormatter;
pub use try_as_error::TryAsError;
pub use utils::merge_not_enough;

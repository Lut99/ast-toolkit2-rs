//  NIBBLE.rs
//    by Lut99
//
//  Description:
//!   Defines the `nibble` parse library of the `ast-toolkit2`.
//!
//!   It is the spiritual successor of the
//!   [`ast-toolkit-snack`](https://github.com/Lut99/ast-toolkit-rs/tree/main/lib/ast-toolkit-snack)-library,
//!   which in turn is a conceptual fork of [`nom`](https://github.com/rust-bakery/nom).
//!   However, instead of being combinator-based, it takes the AST-approach and
//!   defines a (derivable!) [`Parse`]-trait that you can implement on
//!   individual nodes.
//!
//!   In short, it is a much more classic parsing library. However, its focus
//!   has not changed: make robust, error-friendly parsers.
//

// Modules
pub mod convert;
pub mod error;
#[cfg(feature = "proc-macros")]
pub mod macros;
pub mod parsers;
mod slice;

// Imports
use std::error::Error;
use std::fmt::{Debug, Display};

#[cfg(feature = "proc-macros")]
pub use ast_toolkit2_proc_macros::Parsable;
pub use convert::Convert;
pub use error::NibbleError;
pub use slice::Slice;

use crate::diag::Diagnostic;
use crate::loc::Located;

/// Shorthand for including all the traits of this crate.
pub mod prelude {
    pub use super::Parsable;
    pub use super::error::ResultExt;
}


/***** LIBRARY *****/
/// The main trait of the nibble library: defines something parsable.
///
/// Usually, that something is `Self`.
pub trait Parsable<E>: Sized {
    /// The type that formats what we expected if we didn't match the parent item.
    type Formatter: 'static + Debug + Display;
    /// The type of error returned when parsing fails.
    type Error: 'static + Diagnostic<E> + Error + Located;


    /// Generates a description of what is expected when we try to parse this.
    ///
    /// This needn't be complex. If you're parsing an expression, have it generate "an expression";
    /// whatever it is, it should populate `X` in `Expected X`.
    ///
    /// The power comes of making this meaningful to the user. Seeing this word should tell them
    /// what the parser attempted to parse and roughly what they should've given.
    ///
    /// # Returns
    /// An [`Parsable::ExpectsFormatter`] implementing [`Display`] that can format the expected
    /// string.
    fn expects() -> Self::Formatter;

    /// The actual parsing function.
    ///
    /// The goal is to parse from the head of `input` until either:
    /// - `Self` has been parsed, in which case, return `Self` and any part of the `input` not
    ///   matched;
    /// - `Self` was not recognized, but it might be something in another branch, in which case,
    ///   return a [`NibbleError::Unmatched`];
    /// - `Self` was not recognized but it may be if more input is given, in which case, return a
    ///   [`NibbleError::NotEnough`]; or
    /// - `Self` was recognized but the input was illegal, in which case, return a
    ///   [`NibbleError::Error`].
    ///
    /// Furthermore, your function should be optimize for multiple successive calls.
    ///
    /// # Arguments
    /// - `input`: The [`Slice`] representing the input that has yet been unparsed.
    ///
    /// # Returns
    /// A tuple of `Self` and whatever part of `input` remains unparsed.
    ///
    /// # Errors
    /// This function returns with a [`NibbleError`] if the input was somehow not `self`. The
    /// specific variant relates to what extend this was the case.
    fn parse(input: Slice<E>) -> Result<(Self, Slice<E>), NibbleError<Self::Formatter, Self::Error>>;
}

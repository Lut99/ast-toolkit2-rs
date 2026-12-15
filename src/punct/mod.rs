//  PUNCTUATED.rs
//    by Lut99
//
//  Description:
//!   Contributes data structures that have elements alternating between two
//!   types.
//

// Modules
#[cfg(feature = "nonempty")]
pub mod nonempty;
pub mod punctuated;

// Exports
pub use punctuated::Punctuated;
#[cfg(feature = "decl-macros")]
pub use punctuated::punct;
/// Exports all auxillary types from this crate.
pub mod prelude {
    pub use super::{PunctIndex, PushPunctResult, ValueIndex};
}


/***** COMMON *****/
/// Represents a possible index that can be used to index the values explicitly in a
/// [`Punctuated`].
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ValueIndex(pub usize);

/// Represents a possible index that can be used to index the punctuations in a [`Punctuated`].
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct PunctIndex(pub usize);



/// Defines the result of [pushing punctuation](Punctuated::push_punct()) to a [`Punctuated`]-
/// list.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum PushPunctResult<P> {
    /// The punctuation was inserted as new.
    Inserted,
    /// The punctuation was inserted, but overwrite the old one, which is returned here.
    Overwrite(P),
    /// The punctuation was not inserted because there were no values.
    Skipped,
}

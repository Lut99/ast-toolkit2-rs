//  TESTS.rs
//    by Lut99
//
//  Description:
//!   Provides a simple parser matching on a `foo`-tag, for testing-related
//!   purposes.
//

use crate::loc::{Loc, Located};
use crate::nibble::error::{Needed, NibbleError};
use crate::nibble::{Parsable, Slice};


/***** LIBRARY *****/
/// A simple, [`Parsable`] type for use in tests.
///
/// Simply matches the tag `foo`, in a punctuated-style kind of way (i.e., it does not check if
/// there is an identifier immediately following it or something).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Foo(pub Loc);
impl Foo {
    /// The term used for this test parser.
    pub const TERM: &'static str = "foo";
}

// Interfaces
impl Located for Foo {
    #[inline(always)]
    fn loc(&self) -> Loc { self.0 }
}
impl Parsable<u8> for Foo {
    type Formatter = &'static str;
    type Error = !;

    #[inline(always)]
    fn expects() -> Self::Formatter { "\"foo\"" }

    #[inline]
    fn parse(input: Slice<'_, u8>) -> Result<(Self, Slice<'_, u8>), NibbleError<Self::Formatter, Self::Error>> {
        // NOTE: Unfortuantely, we won't directly rely on `macros::parse_term_punct_impl` because
        // that's gated behind the `proc-macros` feature.

        // Read the head of the slice
        let term = Self::TERM.as_bytes();
        let ((slice, loc), rem) = input.head_slice_loc(term.len());

        // For the part they overlap, check if it is the same
        let common_len: usize = slice.len().min(term.len());
        for i in 0..common_len {
            if slice[i] != term[i] {
                return Err(NibbleError::Unmatched(Self::expects(), loc.slice((i..).into())));
            }
        }

        // Check the input isn't too short
        if slice.len() < term.len() {
            let diff = term.len() - slice.len();
            return Err(NibbleError::NotEnough(Self::expects(), Needed::Bounded(diff, diff), loc.slice((slice.len()..).into())));
        }

        // OK, it's a wrap!
        Ok((Self(loc), rem))
    }
}

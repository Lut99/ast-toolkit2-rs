//  MACROS.rs
//    by Lut99
//
//  Description:
//!   Defines formatters, errors and other (public) stuff referred to in
//!   macros.
//

use std::convert::Infallible;
use std::error;
use std::fmt::{Display, Formatter, Result as FResult};
use std::sync::LazyLock;

pub use regex::bytes::{Match, Regex};

use crate::loc::Loc;
use crate::nibble::error::Needed;
use crate::nibble::{NibbleError, Slice};


/***** GLOBALS *****/
/// A special regular expression that is used, by default, to match whitespace.
///
/// Regex: `^\s`.
#[cfg(feature = "regex-unicode")]
pub static WHITESPACE_REGEX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s+").unwrap());
#[cfg(not(feature = "regex-unicode"))]
pub static WHITESPACE_REGEX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[[:space:]]+").unwrap());




/***** PARSE FUNCTIONS *****/
/// Parses the head of the given `input` slice as if we're parsing a terminal with the given binary
/// sequence `term` and expects-string `expects`.
///
/// This is an overload for punctuation, i.e., we don't do additional regex checks to see if the
/// terminal stopped.
pub fn parse_term_punct_impl<'s>(
    expects: &'static str,
    term: &'static str,
    input: Slice<'s, u8>,
) -> Result<(Loc, Slice<'s, u8>), NibbleError<&'static str, Infallible>> {
    // Read the head of the slice
    let term = term.as_bytes();
    let ((slice, loc), rem) = input.head_slice_loc(term.len());

    // For the part they overlap, check if it is the same
    let common_len: usize = slice.len().min(term.len());
    for i in 0..common_len {
        if slice[i] != term[i] {
            return Err(NibbleError::Unmatched(expects, loc.slice((i..).into())));
        }
    }

    // Check the input isn't too short
    if slice.len() < term.len() {
        let diff = term.len() - slice.len();
        return Err(NibbleError::NotEnough(expects, Needed::Bounded(diff, diff), loc.slice((slice.len()..).into())));
    }

    // OK, it's a wrap!
    Ok((loc, rem))
}



/// Parses the head of the given `input` slice as if we're parsing a terminal with the given binary
/// sequence `term` and expects-string `expects`.
///
/// This is an overload for keywords, where we do an additional check that the identifier actually
/// stopped parsing.
pub fn parse_term_kw_impl<'s>(
    expects: &'static str,
    term: &'static str,
    sepcheck: &'static Regex,
    input: Slice<'s, u8>,
) -> Result<(Loc, Slice<'s, u8>), NibbleError<&'static str, Infallible>> {
    // Parse the token normally
    let (loc, rem) = parse_term_punct_impl(expects, term, input)?;

    // Ensure the remainder does not continue with a token
    let (head, _) = rem.head_slice(1);
    if !head.is_empty() && sepcheck.is_match(head) {
        return Err(NibbleError::Unmatched(expects, loc.slice((term.as_bytes().len()..).into())));
    }

    // Else, we good
    Ok((loc, rem))
}



/// Parses the head of the given `input` slice as if we're parsing a literal with the given regex
/// `regex`.
#[track_caller]
pub fn parse_lit_impl<'s>(
    expects: &'static str,
    regex: &'static Regex,
    input: Slice<'s, u8>,
) -> Result<((&'s [u8], Loc), Slice<'s, u8>), NibbleError<&'static str, Infallible>> {
    // Get the entire input as slice and match the regex on that
    let ((slice, loc), _) = input.head_slice_loc(input.len());
    if slice.is_empty() {
        return Err(NibbleError::NotEnough(expects, Needed::AtLeast(1), loc));
    }

    // Match the regex
    let Some(m) = regex.find(slice) else { return Err(NibbleError::Unmatched(expects, loc.slice((0..0).into()))) };
    #[cfg(debug_assertions)]
    if m.start() != 0 {
        panic!("Cannot match on the non-start of the input")
    }

    // Build the output using that match
    Ok(((&slice[..m.end()], loc.slice((..m.end()).into())), input.slice(m.end()..)))
}





/***** FORMATTERS *****/
macro_rules! seq_fmt_impl {
    /* Private methods */
    (__rev($fi:literal $(,$i:literal)*) -> ($($bck:literal),*)) => {
        seq_fmt_impl!(__rev($($i),*) -> ($fi $(,$bck)*));
    };
    (__rev() -> ($($bck:literal),*)) => {
        seq_fmt_impl!(__impl($($bck),*));
    };


    /* Impl */
    (__impl($no:literal $(,$rem:literal)*)) => {
        // Do everything first
        ::paste::paste! {
            #[doc = concat!("Defines an formatter for generating an expects-string for a sequence of ", stringify!($no), " parser(s).")]
            #[derive(Debug, Eq, PartialEq)]
            pub struct [<SeqFormatter $no>]<[<F $no>] $(,[<F $rem>])*> (
                #[doc = concat!("The expects-string for the formatter of the parser at position ", stringify!($no), ".")]
                [<F $no>],
                $(
                    #[doc = concat!("The expects-string for the formatter of the parser at position ", stringify!($rem), ".")]
                    [<F $rem>],
                )*
            );

            // Traits
            impl<[<F $no>]: Display $(,[<F $rem>]: Display)*> Display for [<SeqFormatter $no>]<[<F $no>] $(,[<F $rem>])*> {
                #[inline]
                fn fmt(&self, f: &mut Formatter<'_>) -> FResult {
                    let Self([<f $no>] $(,[<f $rem>])*) = self;
                    Display::fmt([<f $no>], f)?;
                    $(
                        write!(f, ", then ")?;
                        Display::fmt([<f $rem>], f)?;
                    )*
                    Ok(())
                }
            }
        }

        // Then do one level less
        seq_fmt_impl!(__impl($($rem),*));
    };
    (__impl()) => {};


    /* Public interface */
    ($($i:literal),* $(,)?) => {
        seq_fmt_impl!(__rev($($i),*) -> ());
    };
}
seq_fmt_impl!(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16);



macro_rules! branch_fmt_impl {
    /* Private methods */
    (__rev($fi:literal $(,$i:literal)*) -> ($($bck:literal),*)) => {
        branch_fmt_impl!(__rev($($i),*) -> ($fi $(,$bck)*));
    };
    (__rev() -> ($($bck:literal),*)) => {
        branch_fmt_impl!(__impl($($bck),*));
    };


    /* Impl */
    (__impl($no:literal $(,$rem:literal)*)) => {
        // Do everything first
        ::paste::paste! {
            #[doc = concat!("Defines an formatter for generating an expects-string for a branch of ", stringify!($no), " parser(s).")]
            #[derive(Debug, Eq, PartialEq)]
            pub struct [<BranchFormatter $no>]<[<F $no>] $(,[<F $rem>])*> (
                #[doc = concat!("The expects-string for the formatter of the parser at branch ", stringify!($no), ".")]
                [<F $no>],
                $(
                    #[doc = concat!("The expects-string for the formatter of the parser at branch ", stringify!($rem), ".")]
                    [<F $rem>],
                )*
            );

            // Traits
            impl<[<F $no>]: Display $(,[<F $rem>]: Display)*> Display for [<BranchFormatter $no>]<[<F $no>] $(,[<F $rem>])*> {
                #[inline]
                fn fmt(&self, f: &mut Formatter<'_>) -> FResult {
                    let Self([<f $no>] $(,[<f $rem>])*) = self;
                    Display::fmt([<f $no>], f)?;
                    $(
                        write!(f, ", or ")?;
                        Display::fmt([<f $rem>], f)?;
                    )*
                    Ok(())
                }
            }
        }

        // Then do one level less
        branch_fmt_impl!(__impl($($rem),*));
    };
    (__impl()) => {};


    /* Public interface */
    ($($i:literal),* $(,)?) => {
        branch_fmt_impl!(__rev($($i),*) -> ());
    };
}
branch_fmt_impl!(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16);





/***** ERRORS *****/
/// Defines errors when using `#[parse(try_as = ...)]` in the
/// [`Parsable`](derive@super::super::Parsable) derivation macro.
#[cfg(feature = "proc-macros")]
#[derive(Debug, Eq, PartialEq)]
pub enum TryAsError<E1, E2> {
    /// The parsing failed.
    Parse(E1),
    /// The conversion failed.
    TryFrom(E2),
}

// Traits
impl<E1: Display, E2: Display> Display for TryAsError<E1, E2> {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> FResult {
        match self {
            Self::Parse(err) => Display::fmt(err, f),
            Self::TryFrom(err) => Display::fmt(err, f),
        }
    }
}
impl<E1: error::Error, E2: error::Error> error::Error for TryAsError<E1, E2> {
    #[inline]
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        match self {
            Self::Parse(err) => error::Error::source(err),
            Self::TryFrom(err) => error::Error::source(err),
        }
    }
}



macro_rules! error_impl {
    /* Private methods */
    // Swap until...
    (__rev($fi:literal $(, $i:literal)*) -> ($($rev:literal),*)) => {
        error_impl!(__rev($($i),*) -> ($fi $(,$rev)*));
    };
    (__rev() -> ($($rev:literal),*)) => {
        error_impl!(__impl($($rev),*));
    };


    /* Impl */
    (__impl($fi:literal $(, $i:literal)*)) => {
        // Do everything first
        ::paste::paste! {
            #[doc = concat!("Defines an error for parsing a sequence or branch of ", stringify!($fi), " parser(s).")]
            #[derive(Debug, Eq, PartialEq)]
            pub enum [<Error $fi>]<[<E $fi>] $(, [<E $i>])*> {
                #[doc = concat!("Parser at position ", stringify!($fi), " failed.")]
                [<Parser $fi>]([<E $fi>]),
                $(
                    #[doc = concat!("Parser at position ", stringify!($i), " failed.")]
                    [<Parser $i>]([<E $i>]),
                )*
            }

            // Traits
            impl<[<E $fi>]: Display $(,[<E $i>]: Display)*> Display for [<Error $fi>]<[<E $fi>] $(, [<E $i>])*> {
                #[inline]
                fn fmt(&self, f: &mut Formatter<'_>) -> FResult {
                    match self {
                        Self::[<Parser $fi>](err) => Display::fmt(err, f),
                        $(Self::[<Parser $i>](err) => Display::fmt(err, f),)*
                    }
                }
            }
            impl<[<E $fi>]: error::Error $(,[<E $i>]: error::Error)*> error::Error for [<Error $fi>]<[<E $fi>] $(, [<E $i>])*> {
                #[inline]
                fn source(&self) -> Option<&(dyn 'static + error::Error)> {
                    match self {
                        Self::[<Parser $fi>](err) => err.source(),
                        $(Self::[<Parser $i>](err) => err.source(),)*
                    }
                }
            }
        }

        // Then do one level less
        error_impl!(__impl($($i),*));
    };
    (__impl()) => {};


    /* Public interface */
    ($($i:literal),* $(,)?) => {
        error_impl!(__rev($($i),*) -> ());
    };
}
error_impl!(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16);





/***** TESTS *****/
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_term_impl_punct() {
        let input1 = Slice::with_raw_id(0, b".");
        let input2 = Slice::with_raw_id(0, b"..");
        let input3 = Slice::with_raw_id(0, b" .");
        let input4 = Slice::with_raw_id(0, b",");
        let input5 = Slice::with_raw_id(0, b"");

        assert_eq!(parse_term_punct_impl("\".\"", ".", input1), Ok((Loc::encapsulate_range(0, ..1), input1.slice(1..))));
        assert_eq!(parse_term_punct_impl("\".\"", ".", input2), Ok((Loc::encapsulate_range(0, ..1), input2.slice(1..))));
        assert_eq!(parse_term_punct_impl("\".\"", ".", input3), Err(NibbleError::Unmatched("\".\"", Loc::encapsulate_range(0, ..1))));
        assert_eq!(parse_term_punct_impl("\".\"", ".", input4), Err(NibbleError::Unmatched("\".\"", Loc::encapsulate_range(0, ..1))));
        assert_eq!(
            parse_term_punct_impl("\".\"", ".", input5),
            Err(NibbleError::NotEnough("\".\"", Needed::Bounded(1, 1), Loc::encapsulate_range(0, ())))
        );
    }

    #[test]
    fn test_parse_term_impl_keyword() {
        static END_OF_IDENT_REGEX: LazyLock<Regex> = LazyLock::new(|| Regex::new("^[a-zA-Z]").unwrap());

        let input1 = Slice::with_raw_id(0, b"foo");
        let input2 = Slice::with_raw_id(0, b"foofoo");
        let input3 = Slice::with_raw_id(0, b" foo");
        let input4 = Slice::with_raw_id(0, b"for");
        let input5 = Slice::with_raw_id(0, b"f");
        let input6 = Slice::with_raw_id(0, b"");

        assert_eq!(parse_term_kw_impl("\"foo\"", "foo", &END_OF_IDENT_REGEX, input1), Ok((Loc::encapsulate_range(0, ..3), input1.slice(3..))));
        assert_eq!(
            parse_term_kw_impl("\"foo\"", "foo", &END_OF_IDENT_REGEX, input2),
            Err(NibbleError::Unmatched("\"foo\"", Loc::encapsulate_range(0, 3..3)))
        );
        assert_eq!(
            parse_term_kw_impl("\"foo\"", "foo", &END_OF_IDENT_REGEX, input3),
            Err(NibbleError::Unmatched("\"foo\"", Loc::encapsulate_range(0, ..3)))
        );
        assert_eq!(
            parse_term_kw_impl("\"foo\"", "foo", &END_OF_IDENT_REGEX, input4),
            Err(NibbleError::Unmatched("\"foo\"", Loc::encapsulate_range(0, 2..3)))
        );
        assert_eq!(
            parse_term_kw_impl("\"foo\"", "foo", &END_OF_IDENT_REGEX, input5),
            Err(NibbleError::NotEnough("\"foo\"", Needed::Bounded(2, 2), Loc::encapsulate_range(0, 1..1)))
        );
        assert_eq!(
            parse_term_kw_impl("\"foo\"", "foo", &END_OF_IDENT_REGEX, input6),
            Err(NibbleError::NotEnough("\"foo\"", Needed::Bounded(3, 3), Loc::encapsulate_range(0, ())))
        );
    }

    #[test]
    fn test_parse_lit_impl() {
        static NO_REGEX: LazyLock<Regex> = LazyLock::new(|| Regex::new("^[0-9]+").unwrap());

        let input1 = Slice::with_raw_id(0, b"42");
        let input2 = Slice::with_raw_id(0, b"4a2");
        let input3 = Slice::with_raw_id(0, b"a42");
        let input4 = Slice::with_raw_id(0, b" 42");
        let input5 = Slice::with_raw_id(0, b"");

        assert_eq!(
            parse_lit_impl("something matching the regex \"^[0-9]+\"", &NO_REGEX, input1),
            Ok(((b"42".as_slice(), Loc::encapsulate_range(0, ..2)), input1.slice(2..)))
        );
        assert_eq!(
            parse_lit_impl("something matching the regex \"^[0-9]+\"", &NO_REGEX, input2),
            Ok(((b"4".as_slice(), Loc::encapsulate_range(0, ..1)), input2.slice(1..)))
        );
        assert_eq!(
            parse_lit_impl("something matching the regex \"^[0-9]+\"", &NO_REGEX, input3),
            Err(NibbleError::Unmatched("something matching the regex \"^[0-9]+\"", Loc::encapsulate_range(0, 0..0)))
        );
        assert_eq!(
            parse_lit_impl("something matching the regex \"^[0-9]+\"", &NO_REGEX, input4),
            Err(NibbleError::Unmatched("something matching the regex \"^[0-9]+\"", Loc::encapsulate_range(0, 0..0)))
        );
        assert_eq!(
            parse_lit_impl("something matching the regex \"^[0-9]+\"", &NO_REGEX, input5),
            Err(NibbleError::NotEnough("something matching the regex \"^[0-9]+\"", Needed::AtLeast(1), Loc::encapsulate_range(0, ())))
        );
    }
}

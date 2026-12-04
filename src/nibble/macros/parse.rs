//  PARSE.rs
//    by Lut99
//
//  Description:
//!   Implements parse functions doing part of the procedural macros' work.
//

use std::convert::Infallible;

use regex::bytes::Regex;

use super::super::Slice;
use super::super::error::{Needed, NibbleError};
use crate::loc::Loc;


/***** LIBRARY *****/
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





/***** TESTS *****/
#[cfg(test)]
mod tests {
    use std::sync::LazyLock;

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

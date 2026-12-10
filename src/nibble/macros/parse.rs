//  PARSE.rs
//    by Lut99
//
//  Description:
//!   Implements parse functions doing part of the procedural macros' work.
//

use std::convert::Infallible;

use super::super::Slice;
use super::super::error::{Needed, NibbleError};
use crate::loc::{Length, Loc};


/***** LIBRARY *****/
/// Parses the head of the given `input` slice as if we're parsing a terminal with the given binary
/// sequence `term` and expects-string `expects`.
///
/// This is an overload for punctuation, i.e., we don't do additional regex checks to see if the
/// terminal stopped.
pub fn parse_term_punct_impl<'s, F>(
    expects: F,
    term: &'static str,
    input: Slice<'s, u8>,
) -> Result<(Loc, Slice<'s, u8>), NibbleError<F, Infallible>> {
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
pub fn parse_term_kw_impl<'s, F: Clone>(
    expects: F,
    term: &'static str,
    sepcheck: impl FnOnce(&u8) -> bool,
    input: Slice<'s, u8>,
) -> Result<(Loc, Slice<'s, u8>), NibbleError<F, Infallible>> {
    // Parse the token normally
    let (mut loc, rem) = parse_term_punct_impl(expects.clone(), term, input)?;

    // Ensure the remainder does not continue with a token
    let (head, _) = rem.head_slice(1);
    if let [head] = head
        && sepcheck(head)
    {
        loc.range.pos += term.as_bytes().len() as u64;
        loc.range.len = Length::Fixed(1);
        return Err(NibbleError::Unmatched(expects, loc));
    }

    // Else, we good
    Ok((loc, rem))
}





/***** TESTS *****/
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_term_impl_punct() {
        let input1 = Slice::with_raw_id(0, b"@!");
        let input2 = Slice::with_raw_id(0, b"@!@!");
        let input3 = Slice::with_raw_id(0, b" @!");
        let input4 = Slice::with_raw_id(0, b",");
        let input5 = Slice::with_raw_id(0, b"");

        assert_eq!(parse_term_punct_impl("\"@!\"", "@!", input1), Ok((Loc::encapsulate_range(0, ..2), input1.slice(2..))));
        assert_eq!(parse_term_punct_impl("\"@!\"", "@!", input2), Ok((Loc::encapsulate_range(0, ..2), input2.slice(2..))));
        assert_eq!(parse_term_punct_impl("\"@!\"", "@!", input3), Err(NibbleError::Unmatched("\"@!\"", Loc::encapsulate_range(0, ..2))));
        assert_eq!(parse_term_punct_impl("\"@!\"", "@!", input4), Err(NibbleError::Unmatched("\"@!\"", Loc::encapsulate_range(0, ..1))));
        assert_eq!(
            parse_term_punct_impl("\"@!\"", "@!", input5),
            Err(NibbleError::NotEnough("\"@!\"", Needed::Bounded(2, 2), Loc::encapsulate_range(0, ())))
        );
    }

    #[test]
    fn test_parse_term_impl_keyword() {
        let end_of_ident = |&b: &u8| b.is_ascii_alphabetic();

        let input1 = Slice::with_raw_id(0, b"foo");
        let input2 = Slice::with_raw_id(0, b"foofoo");
        let input3 = Slice::with_raw_id(0, b" foo");
        let input4 = Slice::with_raw_id(0, b"for");
        let input5 = Slice::with_raw_id(0, b"f");
        let input6 = Slice::with_raw_id(0, b"");

        assert_eq!(parse_term_kw_impl("\"foo\"", "foo", &end_of_ident, input1), Ok((Loc::encapsulate_range(0, ..3), input1.slice(3..))));
        assert_eq!(
            parse_term_kw_impl("\"foo\"", "foo", &end_of_ident, input2),
            Err(NibbleError::Unmatched("\"foo\"", Loc::encapsulate_range(0, 3..4)))
        );
        assert_eq!(
            parse_term_kw_impl("\"foo\"", "foo", &end_of_ident, input3),
            Err(NibbleError::Unmatched("\"foo\"", Loc::encapsulate_range(0, ..3)))
        );
        assert_eq!(
            parse_term_kw_impl("\"foo\"", "foo", &end_of_ident, input4),
            Err(NibbleError::Unmatched("\"foo\"", Loc::encapsulate_range(0, 2..3)))
        );
        assert_eq!(
            parse_term_kw_impl("\"foo\"", "foo", &end_of_ident, input5),
            Err(NibbleError::NotEnough("\"foo\"", Needed::Bounded(2, 2), Loc::encapsulate_range(0, 1..1)))
        );
        assert_eq!(
            parse_term_kw_impl("\"foo\"", "foo", &end_of_ident, input6),
            Err(NibbleError::NotEnough("\"foo\"", Needed::Bounded(3, 3), Loc::encapsulate_range(0, ())))
        );
    }
}

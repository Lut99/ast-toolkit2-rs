//  DERIVE PARSABLE.rs
//    by Lut99
//
//  Description:
//!   Tests the derivation part of `nibble`.
//

use ast_toolkit2::loc::test::TestLoc;
use ast_toolkit2::nibble::error::{Needed, ParseError};
use ast_toolkit2::nibble::{NibbleError, Parsable, Slice};


/***** AST *****/
#[derive(Debug, Eq, PartialEq, Parsable)]
#[parse(expects = "punctuation")]
pub enum Punct {
    Dot(Dot),
    Comma(Comma),
}

#[derive(Debug, Eq, PartialEq, Parsable)]
pub enum NestedSequence {
    ThreeDots(Dot, Dot, Dot),
    Comma(Comma),
}

#[derive(Debug, Eq, PartialEq, Parsable)]
#[parse(recursive = "a nested sequence")]
pub enum NestedSequenceRecursive {
    ThreeDots(Dot, Dot, Dot),
    Comma(Comma),
}

#[derive(Debug, Eq, PartialEq, Parsable)]
pub enum Skip {
    Dot(Dot),
    #[parse(skip)]
    String(String),
    Comma(Comma),
}



#[derive(Debug, Eq, PartialEq)]
pub struct LitInt {
    value: u64,
    loc:   TestLoc,
}
impl Parsable<u8> for LitInt {
    type Formatter = &'static str;
    type Error = ParseError<std::num::ParseIntError>;

    #[inline]
    fn expects() -> Self::Formatter { "an unsigned integer" }

    #[inline]
    fn parse(input: Slice<u8>) -> Result<(Self, Slice<u8>), NibbleError<Self::Formatter, Self::Error>> {
        // Scan the part of the input that is digits
        let slice = input.as_slice();
        let valid_up_to: usize =
            slice.into_iter().enumerate().find_map(|(i, b)| if !b.is_ascii_digit() { Some(i) } else { None }).unwrap_or(slice.len());

        // Check if we succeeded
        if valid_up_to == 0 && input.is_empty() {
            return Err(NibbleError::NotEnough(Self::expects(), Needed::AtLeast(1), input.error_loc()));
        } else if valid_up_to == 0 {
            return Err(NibbleError::Unmatched(Self::expects(), input.error_loc()));
        }

        // SAFETY: Everything up to `valid` is now a proper number -> which are proper ASCII digits
        let s = unsafe { std::str::from_utf8_unchecked(&slice[..valid_up_to]) };
        let ((_, loc), rem) = input.head_slice_loc(valid_up_to);
        let value = u64::from_str_radix(s, 10).map_err(|err| ParseError(err, loc))?;

        // Build Self
        Ok((Self { value, loc: loc.into() }, rem))
    }
}



#[derive(Debug, Eq, PartialEq, Parsable)]
#[parse(term = ",", whitespace)]
pub struct Comma(TestLoc);
impl From<Dot> for Comma {
    #[inline]
    fn from(value: Dot) -> Self { Self(value.0) }
}

#[derive(Debug, Eq, PartialEq, Parsable)]
#[parse(term = ".")]
pub struct Dot(TestLoc);
impl From<Comma> for Dot {
    #[inline]
    fn from(value: Comma) -> Self { Self(value.0) }
}





// /***** TESTS *****/
// #[test]
// fn test_enum_parsable_punct() {
//     let input1 = Slice::with_raw_id(0, b".");
//     let input2 = Slice::with_raw_id(0, b",");
//     let input3 = Slice::with_raw_id(0, b"a");
//     let input4 = Slice::with_raw_id(0, b"");
//     assert_eq!(Punct::parse(input1), Ok((Punct::Dot(Dot(TestLoc::from(Loc::encapsulate_range(0, ..1)))), input1.slice(1..))));
//     assert_eq!(Punct::parse(input2), Ok((Punct::Comma(Comma(TestLoc::from(Loc::encapsulate_range(0, ..1)))), input2.slice(1..))));
//     assert_eq!(Punct::parse(input3), Err(NibbleError::Unmatched("punctuation", Loc::encapsulate_range(0, 0..0))));
//     assert_eq!(Punct::parse(input4), Err(NibbleError::NotEnough("punctuation", Needed::Bounded(1, 1), Loc::encapsulate_range(0, ()))));
// }
//
// #[test]
// fn test_enum_parsable_nested_sequence() {
//     let input1 = Slice::with_raw_id(0, b"...");
//     let input2 = Slice::with_raw_id(0, b",");
//     let input3 = Slice::with_raw_id(0, b"..");
//     let input4 = Slice::with_raw_id(0, b"a");
//     let input5 = Slice::with_raw_id(0, b"");
//     assert_eq!(
//         NestedSequence::parse(input1),
//         Ok((
//             NestedSequence::ThreeDots(
//                 Dot(TestLoc::from(Loc::encapsulate_range(0, ..1))),
//                 Dot(TestLoc::from(Loc::encapsulate_range(0, 1..2))),
//                 Dot(TestLoc::from(Loc::encapsulate_range(0, 2..3))),
//             ),
//             input1.slice(3..)
//         ))
//     );
//     assert_eq!(NestedSequence::parse(input2), Ok((NestedSequence::Comma(Comma(TestLoc::from(Loc::encapsulate_range(0, ..1)))), input2.slice(1..))));
//     assert_eq!(
//         NestedSequence::parse(input3),
//         Err(NibbleError::NotEnough(
//             BranchFormatter2(SeqFormatter3("\".\"", "\".\"", "\".\""), "\",\""),
//             Needed::Bounded(1, 1),
//             Loc::encapsulate_range(0, 2..2)
//         ))
//     );
//     assert_eq!(
//         NestedSequence::parse(input4),
//         Err(NibbleError::Unmatched(BranchFormatter2(SeqFormatter3("\".\"", "\".\"", "\".\""), "\",\""), Loc::encapsulate_range(0, 0..0)))
//     );
//     assert_eq!(
//         NestedSequence::parse(input5),
//         Err(NibbleError::NotEnough(
//             BranchFormatter2(SeqFormatter3("\".\"", "\".\"", "\".\""), "\",\""),
//             Needed::Bounded(1, 1),
//             Loc::encapsulate_range(0, ())
//         ))
//     );
// }
//
// #[test]
// fn test_enum_parsable_nested_sequence_recursive() {
//     let input1 = Slice::with_raw_id(0, b"...");
//     let input2 = Slice::with_raw_id(0, b",");
//     let input3 = Slice::with_raw_id(0, b"..");
//     let input4 = Slice::with_raw_id(0, b"a");
//     let input5 = Slice::with_raw_id(0, b"");
//     assert_eq!(
//         NestedSequenceRecursive::parse(input1),
//         Ok((
//             NestedSequenceRecursive::ThreeDots(
//                 Dot(TestLoc::from(Loc::encapsulate_range(0, ..1))),
//                 Dot(TestLoc::from(Loc::encapsulate_range(0, 1..2))),
//                 Dot(TestLoc::from(Loc::encapsulate_range(0, 2..3))),
//             ),
//             input1.slice(3..)
//         ))
//     );
//     assert_eq!(
//         NestedSequenceRecursive::parse(input2),
//         Ok((NestedSequenceRecursive::Comma(Comma(TestLoc::from(Loc::encapsulate_range(0, ..1)))), input2.slice(1..)))
//     );
//     assert_eq!(
//         NestedSequenceRecursive::parse(input3),
//         Err(NibbleError::NotEnough("a nested sequence", Needed::Bounded(1, 1), Loc::encapsulate_range(0, 2..2)))
//     );
//     assert_eq!(NestedSequenceRecursive::parse(input4), Err(NibbleError::Unmatched("a nested sequence", Loc::encapsulate_range(0, 0..0))));
//     assert_eq!(
//         NestedSequenceRecursive::parse(input5),
//         Err(NibbleError::NotEnough("a nested sequence", Needed::Bounded(1, 1), Loc::encapsulate_range(0, ())))
//     );
// }
//
// #[test]
// fn test_enum_parsable_skip() {
//     let input1 = Slice::with_raw_id(0, b".");
//     let input2 = Slice::with_raw_id(0, b",");
//     let input3 = Slice::with_raw_id(0, b"a");
//     let input4 = Slice::with_raw_id(0, b"");
//     assert_eq!(Skip::parse(input1), Ok((Skip::Dot(Dot(TestLoc::from(Loc::encapsulate_range(0, ..1)))), input1.slice(1..))));
//     assert_eq!(Skip::parse(input2), Ok((Skip::Comma(Comma(TestLoc::from(Loc::encapsulate_range(0, ..1)))), input2.slice(1..))));
//     assert_eq!(Skip::parse(input3), Err(NibbleError::Unmatched(BranchFormatter2("\".\"", "\",\""), Loc::encapsulate_range(0, 0..0))));
//     assert_eq!(
//         Skip::parse(input4),
//         Err(NibbleError::NotEnough(BranchFormatter2("\".\"", "\",\""), Needed::Bounded(1, 1), Loc::encapsulate_range(0, ())))
//     );
// }

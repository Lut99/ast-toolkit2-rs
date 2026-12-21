//  DERIVE PARSABLE.rs
//    by Lut99
//
//  Description:
//!   Tests the derivation part of `nibble`.
//

use ast_toolkit2::loc::Loc;
use ast_toolkit2::loc::test::TestLoc;
use ast_toolkit2::nibble::error::Needed;
use ast_toolkit2::nibble::macros::seqs::*;
use ast_toolkit2::nibble::parsers::tuples::*;
use ast_toolkit2::nibble::{NibbleError, Parsable, Slice};


/***** AST *****/
#[derive(Debug, Eq, PartialEq, Parsable)]
#[parse(as = Comma)]
enum As {
    Dot(Dot),
}
impl From<Comma> for As {
    #[inline(always)]
    fn from(value: Comma) -> Self { Self::Dot(Dot(value.0)) }
}

#[derive(Debug, Eq, PartialEq, Parsable)]
#[parse(complete)]
enum Complete {
    Dot(Dot),
}

#[derive(Debug, Eq, PartialEq, Parsable)]
#[parse(complete, whitespace)]
enum CompleteWhitespace {
    Dot(Dot),
}

#[derive(Debug, Eq, PartialEq, Parsable)]
enum CompleteVar {
    #[parse(complete)]
    DotComplete(Dot),
    Dot(Dot),
}

#[derive(Debug, Eq, PartialEq, Parsable)]
#[parse(expects = "punctuation")]
enum Punct {
    Dot(Dot),
    Comma(Comma),
}

#[derive(Debug, Eq, PartialEq, Parsable)]
enum NestedSequence {
    ThreeDots(Dot, Dot, Dot),
    Comma(Comma),
}

#[derive(Debug, Eq, PartialEq, Parsable)]
#[parse(recursive = "a nested sequence")]
enum NestedSequenceRecursive {
    ThreeDots(Dot, Dot, Dot),
    Comma(Comma),
}

#[derive(Debug, Eq, PartialEq, Parsable)]
#[allow(unused)]
enum Skip {
    Dot(Dot),
    #[parse(skip)]
    String(String),
    Comma(Comma),
}



#[derive(Debug, Eq, PartialEq, Parsable)]
#[parse(term = ",", whitespace)]
struct Comma(TestLoc);
impl From<Dot> for Comma {
    #[inline]
    fn from(value: Dot) -> Self { Self(value.0) }
}

#[derive(Debug, Eq, PartialEq, Parsable)]
#[parse(term = ".")]
struct Dot(TestLoc);
impl From<Comma> for Dot {
    #[inline]
    fn from(value: Comma) -> Self { Self(value.0) }
}





/***** TESTS *****/
#[test]
fn test_enum_parsable_as() {
    let input1 = Slice::with_raw_id(0, b",");
    let input2 = Slice::with_raw_id(0, b".");
    assert_eq!(As::parse(input1), Ok((As::Dot(Dot(TestLoc::from(Loc::encapsulate_range(0, ..1)))), input1.slice(1..))));
    assert_eq!(As::parse(input2), Err(NibbleError::Unmatched("\",\"", Loc::encapsulate_range(0, ..1))));
}

#[test]
fn test_enum_parsable_complete() {
    let input1 = Slice::with_raw_id(0, b".");
    let input2 = Slice::with_raw_id(0, b".      ");
    let input3 = Slice::with_raw_id(0, b".      ,");
    let input4 = Slice::with_raw_id(0, b".,");
    assert_eq!(Complete::parse(input1), Ok((Complete::Dot(Dot(TestLoc::from(Loc::encapsulate_range(0, ..1)))), input1.slice(1..))));
    assert_eq!(Complete::parse(input2), Err(NibbleError::Unmatched("\".\"", Loc::encapsulate_range(0, 1..2))));
    assert_eq!(Complete::parse(input3), Err(NibbleError::Unmatched("\".\"", Loc::encapsulate_range(0, 1..2))));
    assert_eq!(Complete::parse(input4), Err(NibbleError::Unmatched("\".\"", Loc::encapsulate_range(0, 1..2))));
}

#[test]
fn test_enum_parsable_complete_whitespace() {
    let input1 = Slice::with_raw_id(0, b".");
    let input2 = Slice::with_raw_id(0, b".      ");
    let input3 = Slice::with_raw_id(0, b".      ,");
    let input4 = Slice::with_raw_id(0, b".,");
    assert_eq!(
        CompleteWhitespace::parse(input1),
        Ok((CompleteWhitespace::Dot(Dot(TestLoc::from(Loc::encapsulate_range(0, ..1)))), input1.slice(1..)))
    );
    assert_eq!(
        CompleteWhitespace::parse(input2),
        Ok((CompleteWhitespace::Dot(Dot(TestLoc::from(Loc::encapsulate_range(0, ..1)))), input2.slice(7..)))
    );
    assert_eq!(CompleteWhitespace::parse(input3), Err(NibbleError::Unmatched("\".\"", Loc::encapsulate_range(0, 7..8))));
    assert_eq!(CompleteWhitespace::parse(input4), Err(NibbleError::Unmatched("\".\"", Loc::encapsulate_range(0, 1..2))));
}

#[test]
fn test_enum_parsable_complete_variant() {
    let input1 = Slice::with_raw_id(0, b".");
    let input2 = Slice::with_raw_id(0, b".      ");
    let input3 = Slice::with_raw_id(0, b".      ,");
    let input4 = Slice::with_raw_id(0, b".,");
    assert_eq!(CompleteVar::parse(input1), Ok((CompleteVar::DotComplete(Dot(TestLoc::from(Loc::encapsulate_range(0, ..1)))), input1.slice(1..))));
    assert_eq!(CompleteVar::parse(input2), Ok((CompleteVar::Dot(Dot(TestLoc::from(Loc::encapsulate_range(0, ..1)))), input2.slice(1..))));
    assert_eq!(CompleteVar::parse(input3), Ok((CompleteVar::Dot(Dot(TestLoc::from(Loc::encapsulate_range(0, ..1)))), input3.slice(1..))));
    assert_eq!(CompleteVar::parse(input4), Ok((CompleteVar::Dot(Dot(TestLoc::from(Loc::encapsulate_range(0, ..1)))), input4.slice(1..))));
}

#[test]
fn test_enum_parsable_punct() {
    let input1 = Slice::with_raw_id(0, b".");
    let input2 = Slice::with_raw_id(0, b",");
    let input3 = Slice::with_raw_id(0, b"a");
    let input4 = Slice::with_raw_id(0, b"");
    assert_eq!(Punct::parse(input1), Ok((Punct::Dot(Dot(TestLoc::from(Loc::encapsulate_range(0, ..1)))), input1.slice(1..))));
    assert_eq!(Punct::parse(input2), Ok((Punct::Comma(Comma(TestLoc::from(Loc::encapsulate_range(0, ..1)))), input2.slice(1..))));
    assert_eq!(Punct::parse(input3), Err(NibbleError::Unmatched("punctuation", Loc::encapsulate_range(0, 0..0))));
    assert_eq!(Punct::parse(input4), Err(NibbleError::NotEnough("punctuation", Needed::Bounded(1, 1), Loc::encapsulate_range(0, ()))));
}

#[test]
fn test_enum_parsable_nested_sequence() {
    let input1 = Slice::with_raw_id(0, b"...");
    let input2 = Slice::with_raw_id(0, b",");
    let input3 = Slice::with_raw_id(0, b"..");
    let input4 = Slice::with_raw_id(0, b"a");
    let input5 = Slice::with_raw_id(0, b"");
    assert_eq!(
        NestedSequence::parse(input1),
        Ok((
            NestedSequence::ThreeDots(
                Dot(TestLoc::from(Loc::encapsulate_range(0, ..1))),
                Dot(TestLoc::from(Loc::encapsulate_range(0, 1..2))),
                Dot(TestLoc::from(Loc::encapsulate_range(0, 2..3))),
            ),
            input1.slice(3..)
        ))
    );
    assert_eq!(NestedSequence::parse(input2), Ok((NestedSequence::Comma(Comma(TestLoc::from(Loc::encapsulate_range(0, ..1)))), input2.slice(1..))));
    assert_eq!(
        NestedSequence::parse(input3),
        Err(NibbleError::NotEnough(
            BranchFormatter2(Formatter3("\".\"", "\".\"", "\".\""), "\",\""),
            Needed::Bounded(1, 1),
            Loc::encapsulate_range(0, 2..2)
        ))
    );
    assert_eq!(
        NestedSequence::parse(input4),
        Err(NibbleError::Unmatched(BranchFormatter2(Formatter3("\".\"", "\".\"", "\".\""), "\",\""), Loc::encapsulate_range(0, 0..0)))
    );
    assert_eq!(
        NestedSequence::parse(input5),
        Err(NibbleError::NotEnough(
            BranchFormatter2(Formatter3("\".\"", "\".\"", "\".\""), "\",\""),
            Needed::Bounded(1, 1),
            Loc::encapsulate_range(0, ())
        ))
    );
}

#[test]
fn test_enum_parsable_nested_sequence_recursive() {
    let input1 = Slice::with_raw_id(0, b"...");
    let input2 = Slice::with_raw_id(0, b",");
    let input3 = Slice::with_raw_id(0, b"..");
    let input4 = Slice::with_raw_id(0, b"a");
    let input5 = Slice::with_raw_id(0, b"");
    assert_eq!(
        NestedSequenceRecursive::parse(input1),
        Ok((
            NestedSequenceRecursive::ThreeDots(
                Dot(TestLoc::from(Loc::encapsulate_range(0, ..1))),
                Dot(TestLoc::from(Loc::encapsulate_range(0, 1..2))),
                Dot(TestLoc::from(Loc::encapsulate_range(0, 2..3))),
            ),
            input1.slice(3..)
        ))
    );
    assert_eq!(
        NestedSequenceRecursive::parse(input2),
        Ok((NestedSequenceRecursive::Comma(Comma(TestLoc::from(Loc::encapsulate_range(0, ..1)))), input2.slice(1..)))
    );
    assert_eq!(
        NestedSequenceRecursive::parse(input3),
        Err(NibbleError::NotEnough("a nested sequence", Needed::Bounded(1, 1), Loc::encapsulate_range(0, 2..2)))
    );
    assert_eq!(NestedSequenceRecursive::parse(input4), Err(NibbleError::Unmatched("a nested sequence", Loc::encapsulate_range(0, 0..0))));
    assert_eq!(
        NestedSequenceRecursive::parse(input5),
        Err(NibbleError::NotEnough("a nested sequence", Needed::Bounded(1, 1), Loc::encapsulate_range(0, ())))
    );
}

#[test]
fn test_enum_parsable_skip() {
    let input1 = Slice::with_raw_id(0, b".");
    let input2 = Slice::with_raw_id(0, b",");
    let input3 = Slice::with_raw_id(0, b"a");
    let input4 = Slice::with_raw_id(0, b"");
    assert_eq!(Skip::parse(input1), Ok((Skip::Dot(Dot(TestLoc::from(Loc::encapsulate_range(0, ..1)))), input1.slice(1..))));
    assert_eq!(Skip::parse(input2), Ok((Skip::Comma(Comma(TestLoc::from(Loc::encapsulate_range(0, ..1)))), input2.slice(1..))));
    assert_eq!(Skip::parse(input3), Err(NibbleError::Unmatched(BranchFormatter2("\".\"", "\",\""), Loc::encapsulate_range(0, 0..0))));
    assert_eq!(
        Skip::parse(input4),
        Err(NibbleError::NotEnough(BranchFormatter2("\".\"", "\",\""), Needed::Bounded(1, 1), Loc::encapsulate_range(0, ())))
    );
}

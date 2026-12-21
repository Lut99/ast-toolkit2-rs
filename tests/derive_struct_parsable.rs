//  DERIVE PARSABLE.rs
//    by Lut99
//
//  Description:
//!   Tests the derivation part of `nibble`.
//

use ast_toolkit2::loc::Loc;
use ast_toolkit2::loc::test::TestLoc;
use ast_toolkit2::nibble::error::{Needed, ParseError};
use ast_toolkit2::nibble::macros::{CutError, TermFormatter};
use ast_toolkit2::nibble::parsers::tuples::*;
use ast_toolkit2::nibble::{NibbleError, Parsable, Slice};


/***** AST *****/
#[derive(Debug, Eq, PartialEq, Parsable)]
struct LitIntDot {
    lit: LitInt,
    dot: Dot,
}

#[derive(Debug, Eq, PartialEq, Parsable)]
struct Tuple(Comma, Dot);

#[derive(Debug, Eq, PartialEq, Parsable)]
#[parse(expected = "a silly example")]
struct FnDot {
    fn_token: Fn,
    dot:      Dot,
}

#[derive(Debug, Eq, PartialEq, Parsable)]
struct As {
    #[parse(as = Comma)]
    dot: Dot,
}

#[derive(Debug, Eq, PartialEq, Parsable)]
struct Skip {
    dot:   Dot,
    #[parse(skip)]
    extra: String,
}

#[derive(Debug, Eq, PartialEq, Parsable)]
struct SkipLong {
    dot1:  Dot,
    #[parse(skip)]
    extra: String,
    dot2:  Dot,
}

#[derive(Debug, Eq, PartialEq, Parsable)]
struct Cut {
    dot1: Dot,
    #[parse(cut)]
    dot2: Dot,
}

#[derive(Debug, Eq, PartialEq, Parsable)]
#[parse(complete)]
struct Complete(Dot);

#[derive(Debug, Eq, PartialEq, Parsable)]
#[parse(complete, whitespace = Whitespace)]
struct CompleteWhitespace(Dot);

#[derive(Debug, Eq, PartialEq, Parsable)]
struct Long(Dot, Dot, Dot, Dot, Dot, Dot, Dot, Dot, Dot, Dot, Dot, Dot, Dot, Dot, Dot, Dot, Dot);

#[derive(Debug, Eq, PartialEq, Parsable)]
#[parse(as = Dot)]
struct Empty;
impl From<Dot> for Empty {
    #[inline]
    fn from(_value: Dot) -> Self { Self }
}



#[derive(Debug, Eq, PartialEq)]
struct LitInt {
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
struct Punct<T>(T, Dot);


const FN: &'static str = "fn";

#[derive(Debug, Eq, PartialEq, Parsable)]
#[parse(term = FN, sep = |&b: &u8| b.is_ascii_alphabetic(), whitespace = Whitespace)]
struct Fn(TestLoc);

#[derive(Debug, Eq, PartialEq, Parsable)]
#[parse(term = ",", whitespace)]
struct Comma(TestLoc);
impl From<Dot> for Comma {
    #[inline]
    fn from(value: Dot) -> Self { Self(value.0) }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Parsable)]
#[node(term = ".")]
struct Dot(TestLoc);
impl From<Comma> for Dot {
    #[inline]
    fn from(value: Comma) -> Self { Self(value.0) }
}



#[derive(Debug, Eq, PartialEq, Parsable)]
struct Recursive1(Dot, Option<Recursive2>);

#[derive(Debug, Eq, PartialEq, Parsable)]
#[parse(recursive = "howdy")]
struct Recursive2(Box<Recursive1>);



struct Whitespace;
impl Parsable<u8> for Whitespace {
    type Formatter = &'static str;
    type Error = !;

    #[inline(always)]
    fn expects() -> Self::Formatter { "whitespace" }

    #[inline(always)]
    fn parse(input: Slice<u8>) -> Result<(Self, Slice<u8>), NibbleError<Self::Formatter, Self::Error>> {
        // We just default to the default, but you get the idea
        Ok((Self, input.pop_whitespace()))
    }
}





/***** TESTS *****/
#[test]
fn test_struct_parsable_seq() {
    let input1 = Slice::with_raw_id(0, b"12.");
    let input2 = Slice::with_raw_id(0, b"9999999.");
    let input3 = Slice::with_raw_id(0, b"12");
    let input4 = Slice::with_raw_id(0, b".");
    let input5 = Slice::with_raw_id(0, b"99999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999.");
    let input6 = Slice::with_raw_id(0, b"");
    assert_eq!(
        LitIntDot::parse(input1),
        Ok((
            LitIntDot {
                lit: LitInt { value: 12, loc: TestLoc::from(Loc::encapsulate_range(0, 0..2)) },
                dot: Dot(TestLoc::from(Loc::encapsulate_range(0, 2..3))),
            },
            input1.slice(3..)
        ))
    );
    assert_eq!(
        LitIntDot::parse(input2),
        Ok((
            LitIntDot {
                lit: LitInt { value: 9999999, loc: TestLoc::from(Loc::encapsulate_range(0, 0..7)) },
                dot: Dot(TestLoc::from(Loc::encapsulate_range(0, 7..8))),
            },
            input2.slice(8..)
        ))
    );
    assert_eq!(
        LitIntDot::parse(input3),
        Err(NibbleError::NotEnough(Formatter2("an unsigned integer", "\".\""), Needed::Bounded(1, 1), Loc::encapsulate_range(0, 2..2)))
    );
    assert_eq!(LitIntDot::parse(input4), Err(NibbleError::Unmatched(Formatter2("an unsigned integer", "\".\""), Loc::encapsulate_range(0, ()))));
    assert_eq!(
        LitIntDot::parse(input5),
        Err(NibbleError::Error(Error2::Parser1(ParseError(
            u64::from_str_radix("99999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999", 10)
                .unwrap_err(),
            Loc::encapsulate_range(0, ..104)
        ))))
    );
    assert_eq!(
        LitIntDot::parse(input6),
        Err(NibbleError::NotEnough(Formatter2("an unsigned integer", "\".\""), Needed::AtLeast(1), Loc::encapsulate_range(0, ())))
    );
}

#[test]
fn test_struct_parsable_seq_tuple() {
    let input1 = Slice::with_raw_id(0, b",.");
    let input2 = Slice::with_raw_id(0, b",");
    let input3 = Slice::with_raw_id(0, b".");
    let input4 = Slice::with_raw_id(0, b"");
    assert_eq!(
        Tuple::parse(input1),
        Ok((Tuple(Comma(TestLoc::from(Loc::encapsulate_range(0, 0..1))), Dot(TestLoc::from(Loc::encapsulate_range(0, 1..2)))), input1.slice(2..)))
    );
    assert_eq!(
        Tuple::parse(input2),
        Err(NibbleError::NotEnough(Formatter2("\",\"", "\".\""), Needed::Bounded(1, 1), Loc::encapsulate_range(0, 1..1)))
    );
    assert_eq!(Tuple::parse(input3), Err(NibbleError::Unmatched(Formatter2("\",\"", "\".\""), Loc::encapsulate_range(0, ..1))));
    assert_eq!(Tuple::parse(input4), Err(NibbleError::NotEnough(Formatter2("\",\"", "\".\""), Needed::Bounded(1, 1), Loc::encapsulate_range(0, ()))));
}

#[test]
fn test_struct_parsable_seq_expects() {
    let input1 = Slice::with_raw_id(0, b"fn.");
    let input2 = Slice::with_raw_id(0, b"fn");
    let input3 = Slice::with_raw_id(0, b".");
    let input4 = Slice::with_raw_id(0, b"");
    assert_eq!(
        FnDot::parse(input1),
        Ok((
            FnDot { fn_token: Fn(TestLoc::from(Loc::encapsulate_range(0, 0..2))), dot: Dot(TestLoc::from(Loc::encapsulate_range(0, 2..3))) },
            input1.slice(3..)
        ))
    );
    assert_eq!(FnDot::parse(input2), Err(NibbleError::NotEnough("a silly example", Needed::Bounded(1, 1), Loc::encapsulate_range(0, 2..2))));
    assert_eq!(FnDot::parse(input3), Err(NibbleError::Unmatched("a silly example", Loc::encapsulate_range(0, ..1))));
    assert_eq!(FnDot::parse(input4), Err(NibbleError::NotEnough("a silly example", Needed::Bounded(2, 2), Loc::encapsulate_range(0, 0..0))));
}

#[test]
fn test_struct_parsable_seq_as() {
    let input1 = Slice::with_raw_id(0, b",");
    let input2 = Slice::with_raw_id(0, b".");
    let input3 = Slice::with_raw_id(0, b"fn");
    let input4 = Slice::with_raw_id(0, b"");
    assert_eq!(As::parse(input1), Ok((As { dot: Dot(TestLoc::from(Loc::encapsulate_range(0, ..1))) }, input1.slice(1..))));
    assert_eq!(As::parse(input2), Err(NibbleError::Unmatched("\",\"", Loc::encapsulate_range(0, ..1))));
    assert_eq!(As::parse(input3), Err(NibbleError::Unmatched("\",\"", Loc::encapsulate_range(0, ..1))));
    assert_eq!(As::parse(input4), Err(NibbleError::NotEnough("\",\"", Needed::Bounded(1, 1), Loc::encapsulate_range(0, 0..0))));
}

#[test]
fn test_struct_parsable_seq_skip() {
    let input1 = Slice::with_raw_id(0, b".");
    let input2 = Slice::with_raw_id(0, b"fn");
    let input3 = Slice::with_raw_id(0, b"");
    assert_eq!(
        Skip::parse(input1),
        Ok((Skip { dot: Dot(TestLoc::from(Loc::encapsulate_range(0, ..1))), extra: Default::default() }, input1.slice(1..)))
    );
    assert_eq!(Skip::parse(input2), Err(NibbleError::Unmatched("\".\"", Loc::encapsulate_range(0, ..1))));
    assert_eq!(Skip::parse(input3), Err(NibbleError::NotEnough("\".\"", Needed::Bounded(1, 1), Loc::encapsulate_range(0, 0..0))));

    let input1 = Slice::with_raw_id(0, b"..");
    let input2 = Slice::with_raw_id(0, b".");
    let input3 = Slice::with_raw_id(0, b"fn");
    let input4 = Slice::with_raw_id(0, b"");
    assert_eq!(
        SkipLong::parse(input1),
        Ok((
            SkipLong {
                dot1:  Dot(TestLoc::from(Loc::encapsulate_range(0, ..1))),
                dot2:  Dot(TestLoc::from(Loc::encapsulate_range(0, 1..2))),
                extra: Default::default(),
            },
            input1.slice(2..)
        ))
    );
    assert_eq!(
        SkipLong::parse(input2),
        Err(NibbleError::NotEnough(Formatter2("\".\"", "\".\""), Needed::Bounded(1, 1), Loc::encapsulate_range(0, 1..1)))
    );
    assert_eq!(SkipLong::parse(input3), Err(NibbleError::Unmatched(Formatter2("\".\"", "\".\""), Loc::encapsulate_range(0, ..1))));
    assert_eq!(
        SkipLong::parse(input4),
        Err(NibbleError::NotEnough(Formatter2("\".\"", "\".\""), Needed::Bounded(1, 1), Loc::encapsulate_range(0, 0..0)))
    );
}

#[test]
fn test_struct_parsable_seq_cut() {
    let input1 = Slice::with_raw_id(0, b".,");
    assert_eq!(
        Cut::parse(input1),
        Err(NibbleError::Error(Error2::Parser2(CutError(NibbleError::Unmatched("\".\"", Loc::encapsulate_range(0, 1..2))))))
    );
}

#[test]
fn test_struct_parsable_seq_complete() {
    let input1 = Slice::with_raw_id(0, b".");
    let input2 = Slice::with_raw_id(0, b".      ");
    let input3 = Slice::with_raw_id(0, b".      ,");
    let input4 = Slice::with_raw_id(0, b".,");
    assert_eq!(Complete::parse(input1), Ok((Complete(Dot(TestLoc(Loc::encapsulate_range(0, ..1)))), input1.slice(1..))));
    assert_eq!(Complete::parse(input2), Err(NibbleError::Unmatched("\".\"", Loc::encapsulate_range(0, 1..2))));
    assert_eq!(Complete::parse(input3), Err(NibbleError::Unmatched("\".\"", Loc::encapsulate_range(0, 1..2))));
    assert_eq!(Complete::parse(input4), Err(NibbleError::Unmatched("\".\"", Loc::encapsulate_range(0, 1..2))));
}

#[test]
fn test_struct_parsable_seq_complete_whitespace() {
    let input1 = Slice::with_raw_id(0, b".");
    let input2 = Slice::with_raw_id(0, b".      ");
    let input3 = Slice::with_raw_id(0, b".      ,");
    let input4 = Slice::with_raw_id(0, b".,");
    assert_eq!(CompleteWhitespace::parse(input1), Ok((CompleteWhitespace(Dot(TestLoc(Loc::encapsulate_range(0, ..1)))), input1.slice(1..))));
    assert_eq!(CompleteWhitespace::parse(input2), Ok((CompleteWhitespace(Dot(TestLoc(Loc::encapsulate_range(0, ..1)))), input1.slice(1..))));
    assert_eq!(CompleteWhitespace::parse(input3), Err(NibbleError::Unmatched("\".\"", Loc::encapsulate_range(0, 7..8))));
    assert_eq!(CompleteWhitespace::parse(input4), Err(NibbleError::Unmatched("\".\"", Loc::encapsulate_range(0, 1..2))));
}

#[test]
fn test_struct_parsable_seq_long() {
    let input1 = Slice::with_raw_id(0, b".................");
    let input2 = Slice::with_raw_id(0, b"................");
    let dots: Vec<Dot> = (0..17).into_iter().map(|i| Dot(Loc::encapsulate_range(0, i..i + 1).into())).collect();
    assert_eq!(
        Long::parse(input1),
        Ok((
            Long(
                dots[0], dots[1], dots[2], dots[3], dots[4], dots[5], dots[6], dots[7], dots[8], dots[9], dots[10], dots[11], dots[12], dots[13],
                dots[14], dots[15], dots[16]
            ),
            input1.slice(17..)
        ))
    );
    assert_eq!(
        Long::parse(input2),
        Err(NibbleError::NotEnough(
            Formatter16(
                "\".\"",
                "\".\"",
                "\".\"",
                "\".\"",
                "\".\"",
                "\".\"",
                "\".\"",
                "\".\"",
                "\".\"",
                "\".\"",
                "\".\"",
                "\".\"",
                "\".\"",
                "\".\"",
                "\".\"",
                Formatter2("\".\"", "\".\"")
            ),
            Needed::Bounded(1, 1),
            Loc::encapsulate_range(0, 16..16),
        ))
    );
}

#[test]
fn test_struct_parsable_empty() {
    let input1 = Slice::with_raw_id(0, b".");
    let input2 = Slice::with_raw_id(0, b"fn");
    let input3 = Slice::with_raw_id(0, b"");
    assert_eq!(Empty::parse(input1), Ok((Empty, input1.slice(1..))));
    assert_eq!(Empty::parse(input2), Err(NibbleError::Unmatched("\".\"", Loc::encapsulate_range(0, ..1))));
    assert_eq!(Empty::parse(input3), Err(NibbleError::NotEnough("\".\"", Needed::Bounded(1, 1), Loc::encapsulate_range(0, 0..0))));
}

#[test]
fn test_struct_parsable_lit() {
    let input1 = Slice::with_raw_id(0, b"12");
    let input2 = Slice::with_raw_id(0, b"0012");
    let input3 = Slice::with_raw_id(0, b"999999999");
    let input4 = Slice::with_raw_id(0, b"1a2");
    let input5 = Slice::with_raw_id(0, b"99999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999");
    let input6 = Slice::with_raw_id(0, b"a12");
    let input7 = Slice::with_raw_id(0, b"");
    assert_eq!(LitInt::parse(input1), Ok((LitInt { value: 12, loc: TestLoc::from(Loc::encapsulate_range(0, 0..2)) }, input1.slice(2..))));
    assert_eq!(LitInt::parse(input2), Ok((LitInt { value: 12, loc: TestLoc::from(Loc::encapsulate_range(0, 0..4)) }, input2.slice(4..))));
    assert_eq!(LitInt::parse(input3), Ok((LitInt { value: 999999999, loc: TestLoc::from(Loc::encapsulate_range(0, 0..9)) }, input3.slice(9..))));
    assert_eq!(LitInt::parse(input4), Ok((LitInt { value: 1, loc: TestLoc::from(Loc::encapsulate_range(0, 0..1)) }, input4.slice(1..))));
    assert_eq!(
        LitInt::parse(input5),
        Err(NibbleError::Error(ParseError(
            u64::from_str_radix("99999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999", 10)
                .unwrap_err(),
            Loc::encapsulate_range(0, ..104)
        )))
    );
    assert_eq!(LitInt::parse(input6), Err(NibbleError::Unmatched("an unsigned integer", Loc::encapsulate_range(0, ()))));
    assert_eq!(LitInt::parse(input7), Err(NibbleError::NotEnough("an unsigned integer", Needed::AtLeast(1), Loc::encapsulate_range(0, ()))));
}

#[test]
fn test_struct_parsable_gens() {
    let input1 = Slice::with_raw_id(0, b"..");
    let input2 = Slice::with_raw_id(0, b",.");
    assert_eq!(
        Punct::<Dot>::parse(input1),
        Ok((Punct(Dot(TestLoc::from(Loc::encapsulate_range(0, ..1))), Dot(TestLoc::from(Loc::encapsulate_range(0, 1..2)))), input1.slice(2..)))
    );
    assert_eq!(Punct::<Dot>::parse(input2), Err(NibbleError::Unmatched(Formatter2("\".\"", "\".\""), Loc::encapsulate_range(0, ..1))));
    assert_eq!(Punct::<Comma>::parse(input1), Err(NibbleError::Unmatched(Formatter2("\",\"", "\".\""), Loc::encapsulate_range(0, ..1))));
    assert_eq!(
        Punct::<Comma>::parse(input2),
        Ok((Punct(Comma(TestLoc::from(Loc::encapsulate_range(0, ..1))), Dot(TestLoc::from(Loc::encapsulate_range(0, 1..2)))), input1.slice(2..)))
    );
}

#[test]
fn test_struct_parsable_term_whitespace() {
    let input1 = Slice::with_raw_id(0, b", ,");
    let input2 = Slice::with_raw_id(0, b"    , ,");
    let input3 = Slice::with_raw_id(0, b"    ,     ,");
    assert_eq!(Comma::parse(input1), Ok((Comma(TestLoc::from(Loc::encapsulate_range(0, 0..1))), input1.slice(1..))));
    assert_eq!(Comma::parse(input2), Ok((Comma(TestLoc::from(Loc::encapsulate_range(0, 4..5))), input2.slice(5..))));
    assert_eq!(Comma::parse(input3), Ok((Comma(TestLoc::from(Loc::encapsulate_range(0, 4..5))), input3.slice(5..))));
}

#[test]
fn test_struct_parsable_kw_term() {
    let input1 = Slice::with_raw_id(0, b"fn");
    let input2 = Slice::with_raw_id(0, b"fn fn");
    let input3 = Slice::with_raw_id(0, b"fnfn");
    let input4 = Slice::with_raw_id(0, b"fa");
    let input5 = Slice::with_raw_id(0, b".");
    let input6 = Slice::with_raw_id(0, b"f");
    let input7 = Slice::with_raw_id(0, b"");
    assert_eq!(Fn::parse(input1), Ok((Fn(TestLoc::from(Loc::encapsulate_range(0, 0..2))), input1.slice(2..))));
    assert_eq!(Fn::parse(input2), Ok((Fn(TestLoc::from(Loc::encapsulate_range(0, 0..2))), input2.slice(2..))));
    assert_eq!(Fn::parse(input3), Err(NibbleError::Unmatched(TermFormatter("fn"), Loc::encapsulate_range(0, 2..3))));
    assert_eq!(Fn::parse(input4), Err(NibbleError::Unmatched(TermFormatter("fn"), Loc::encapsulate_range(0, 1..2))));
    assert_eq!(Fn::parse(input5), Err(NibbleError::Unmatched(TermFormatter("fn"), Loc::encapsulate_range(0, ..1))));
    assert_eq!(Fn::parse(input6), Err(NibbleError::NotEnough(TermFormatter("fn"), Needed::Bounded(1, 1), Loc::encapsulate_range(0, 1..1))));
    assert_eq!(Fn::parse(input7), Err(NibbleError::NotEnough(TermFormatter("fn"), Needed::Bounded(2, 2), Loc::encapsulate_range(0, ()))));
}

#[test]
fn test_struct_parsable_punct_term() {
    let input1 = Slice::with_raw_id(0, b".");
    let input2 = Slice::with_raw_id(0, b". .");
    let input3 = Slice::with_raw_id(0, b"..");
    let input4 = Slice::with_raw_id(0, b",");
    let input5 = Slice::with_raw_id(0, b"");
    assert_eq!(Dot::parse(input1), Ok((Dot(TestLoc::from(Loc::encapsulate_range(0, 0..1))), input1.slice(1..))));
    assert_eq!(Dot::parse(input2), Ok((Dot(TestLoc::from(Loc::encapsulate_range(0, 0..1))), input2.slice(1..))));
    assert_eq!(Dot::parse(input3), Ok((Dot(TestLoc::from(Loc::encapsulate_range(0, 0..1))), input3.slice(1..))));
    assert_eq!(Dot::parse(input4), Err(NibbleError::Unmatched("\".\"", Loc::encapsulate_range(0, ..1))));
    assert_eq!(Dot::parse(input5), Err(NibbleError::NotEnough("\".\"", Needed::Bounded(1, 1), Loc::encapsulate_range(0, ()))));
}

#[test]
fn test_struct_recursive() {
    let input1 = Slice::with_raw_id(0, b"..");
    assert_eq!(
        Recursive1::parse(input1).unwrap_or_else(|_| panic!("Somehow, the parser failed ://")),
        (
            Recursive1(
                Dot(TestLoc::from(Loc::encapsulate_range(0, ..1))),
                Some(Recursive2(Box::new(Recursive1(Dot(TestLoc::from(Loc::encapsulate_range(0, 1..2))), None))))
            ),
            input1.slice(2..)
        )
    );
}

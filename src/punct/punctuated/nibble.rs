//  NIBBLE.rs
//    by Lut99
//
//  Description:
//!   Provides auxillary types for the [`Parsable`] implementation on
//!   [`Punctuated`].
//

use std::error::Error;
use std::fmt::{self, Display, Result as FResult};

use super::Punctuated;
use crate::diag::{Diag, Diagnostic};
use crate::loc::{Loc, Located};
use crate::nibble::error::NibbleError;
use crate::nibble::parsers::atleast::Collection;
use crate::nibble::{Parsable, Slice};


/***** FORMATTERS *****/
#[derive(Debug, Eq, PartialEq)]
pub struct PunctFormatter<V, P>(pub V, pub P);
impl<V: Display, P: Display> Display for PunctFormatter<V, P> {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> FResult {
        Display::fmt(&self.0, f)?;
        write!(f, " punctuated by ")?;
        Display::fmt(&self.1, f)
    }
}





/***** ERRORS *****/
#[derive(Debug, Eq, PartialEq)]
pub enum PunctError<V, P> {
    Value(V),
    Punct(P),
}
impl<V: Display, P: Display> Display for PunctError<V, P> {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> FResult {
        match self {
            Self::Value(v) => Display::fmt(v, f),
            Self::Punct(p) => Display::fmt(p, f),
        }
    }
}
impl<V: Error, P: Error> Error for PunctError<V, P> {
    #[inline]
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Value(v) => v.source(),
            Self::Punct(p) => p.source(),
        }
    }
}
impl<V: Located, P: Located> Located for PunctError<V, P> {
    #[inline]
    fn loc(&self) -> Loc {
        match self {
            Self::Value(v) => v.loc(),
            Self::Punct(p) => p.loc(),
        }
    }
}
impl<V: Diagnostic<E>, P: Diagnostic<E>, E> Diagnostic<E> for PunctError<V, P> {
    #[inline]
    fn as_diag(&self) -> Diag<E> {
        match self {
            Self::Value(v) => v.as_diag(),
            Self::Punct(p) => p.as_diag(),
        }
    }
}





/***** IMPLS *****/
impl<V, P> Collection for Punctuated<V, P> {
    #[inline(always)]
    fn len(&self) -> usize { <Punctuated<V, P>>::len(self) }
}



impl<V: Parsable<E>, P: Parsable<E>, E> Parsable<E> for Punctuated<V, P> {
    type Formatter = PunctFormatter<V::Formatter, P::Formatter>;
    type Error = PunctError<V::Error, P::Error>;

    #[inline]
    fn expects() -> Self::Formatter { PunctFormatter(V::expects(), P::expects()) }

    #[inline]
    fn parse(mut rem: Slice<E>) -> Result<(Self, Slice<E>), crate::nibble::NibbleError<Self::Formatter, Self::Error>> {
        // Start parsing alternating...
        let mut res = Punctuated::new();
        loop {
            // Parse the value, first
            // NOTE: Even if this fails and we didn't parse a value, totally legal, `Punctuated`
            // accepts trailing punct :)
            match V::parse(rem) {
                Ok((value, rem2)) => {
                    res.push_value(value);
                    rem = rem2;
                },
                Err(NibbleError::Unmatched(_, _) | NibbleError::NotEnough(_, _, _)) => return Ok((res, rem)),
                Err(NibbleError::Error(err)) => return Err(NibbleError::Error(PunctError::Value(err))),
            }

            // Then parse the punctuation
            match P::parse(rem) {
                Ok((punct, rem2)) => {
                    res.push_punct(punct);
                    rem = rem2;
                },
                Err(NibbleError::Unmatched(_, _) | NibbleError::NotEnough(_, _, _)) => return Ok((res, rem)),
                Err(NibbleError::Error(err)) => return Err(NibbleError::Error(PunctError::Punct(err))),
            }
        }
    }
}





/***** TESTS *****/
#[cfg(test)]
mod tests {
    use std::convert::Infallible;

    use super::*;
    use crate::loc::Loc;
    use crate::nibble::error::Needed;


    #[derive(Debug, Eq, PartialEq)]
    struct Foo(Loc);
    impl Parsable<u8> for Foo {
        type Formatter = &'static str;
        type Error = Infallible;

        #[inline]
        fn expects() -> Self::Formatter { "\"foo\"" }

        #[inline]
        fn parse(input: Slice<u8>) -> Result<(Self, Slice<u8>), NibbleError<Self::Formatter, Self::Error>> {
            let term = b"foo";
            let ((slice, loc), rem) = input.head_slice_loc(term.len());
            let common_len: usize = slice.len().min(term.len());
            for i in 0..common_len {
                if slice[i] != term[i] {
                    return Err(NibbleError::Unmatched(Self::expects(), loc.slice((i..).into())));
                }
            }
            if slice.len() < term.len() {
                return Err(NibbleError::NotEnough(
                    Self::expects(),
                    Needed::Bounded(term.len() - slice.len(), term.len() - slice.len()),
                    loc.slice((term.len()..).into()),
                ));
            }
            Ok((Self(loc), rem))
        }
    }

    #[derive(Debug, Eq, PartialEq)]
    struct Comma(Loc);
    impl Parsable<u8> for Comma {
        type Formatter = &'static str;
        type Error = Infallible;

        #[inline]
        fn expects() -> Self::Formatter { "\",\"" }

        #[inline]
        fn parse(input: Slice<u8>) -> Result<(Self, Slice<u8>), NibbleError<Self::Formatter, Self::Error>> {
            let term = b",";
            let ((slice, loc), rem) = input.head_slice_loc(term.len());
            let common_len: usize = slice.len().min(term.len());
            for i in 0..common_len {
                if slice[i] != term[i] {
                    return Err(NibbleError::Unmatched(Self::expects(), loc.slice((i..).into())));
                }
            }
            if slice.len() < term.len() {
                return Err(NibbleError::NotEnough(
                    Self::expects(),
                    Needed::Bounded(term.len() - slice.len(), term.len() - slice.len()),
                    loc.slice((term.len()..).into()),
                ));
            }
            Ok((Self(loc), rem))
        }
    }


    #[test]
    fn test_punctuated_parse() {
        let input1 = Slice::with_raw_id(0, b"foo,foo,foo");
        let input2 = Slice::with_raw_id(0, b"foo,");
        let input3 = Slice::with_raw_id(0, b"foo");
        let input4 = Slice::with_raw_id(0, b"");
        let input5 = Slice::with_raw_id(0, b",");

        assert_eq!(
            Punctuated::<Foo, Comma>::parse(input1),
            Ok((
                {
                    let mut punct = Punctuated::new();
                    punct.push_value(Foo(Loc::encapsulate_range(0, ..3)));
                    punct.push_punct(Comma(Loc::encapsulate_range(0, 3..4)));
                    punct.push_value(Foo(Loc::encapsulate_range(0, 4..7)));
                    punct.push_punct(Comma(Loc::encapsulate_range(0, 7..8)));
                    punct.push_value(Foo(Loc::encapsulate_range(0, 8..11)));
                    punct
                },
                input1.slice(11..)
            ))
        );
        assert_eq!(
            Punctuated::<Foo, Comma>::parse(input2),
            Ok((
                {
                    let mut punct = Punctuated::new();
                    punct.push_value(Foo(Loc::encapsulate_range(0, ..3)));
                    punct.push_punct(Comma(Loc::encapsulate_range(0, 3..4)));
                    punct
                },
                input2.slice(4..)
            ))
        );
        assert_eq!(
            Punctuated::<Foo, Comma>::parse(input3),
            Ok((
                {
                    let mut punct = Punctuated::new();
                    punct.push_value(Foo(Loc::encapsulate_range(0, ..3)));
                    punct
                },
                input3.slice(3..)
            ))
        );
        assert_eq!(Punctuated::<Foo, Comma>::parse(input4), Ok((Punctuated::new(), input4)));
        assert_eq!(Punctuated::<Foo, Comma>::parse(input5), Ok((Punctuated::new(), input5)));
    }
}

//  NIBBLE.rs
//    by Lut99
//
//  Description:
//!   Provides auxillary types for the [`Parsable`] implementation on
//!   [`PunctuatedNonEmpty`].
//

use std::fmt::{self, Display, Result as FResult};

use super::super::punctuated::Punctuated;
use super::PunctuatedNonEmpty;
use crate::nibble::error::{Needed, NibbleError, ResultExt as _};
use crate::nibble::parsers::atleast::Collection;
use crate::nibble::{Parsable, Slice};


/***** TYPES *****/
/// Errors occurring when parsing [`PunctuatedNonEmpty`]s.
pub type PunctNonEmptyError<V, P> = super::super::punctuated::nibble::PunctError<V, P>;





/***** FORMATTERS *****/
/// Formatter for parsing [`PunctuatedNonEmpty`]s.
#[derive(Debug, Eq, PartialEq)]
pub struct PunctNonEmptyFormatter<V, P>(pub V, pub P);
impl<V: Display, P: Display> Display for PunctNonEmptyFormatter<V, P> {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> FResult {
        write!(f, "at least one occurrence of ")?;
        Display::fmt(&self.0, f)?;
        write!(f, " punctuated by ")?;
        Display::fmt(&self.1, f)
    }
}





/***** IMPLS *****/
impl<V, P> Collection for PunctuatedNonEmpty<V, P> {
    #[inline(always)]
    fn len(&self) -> usize { <PunctuatedNonEmpty<V, P>>::len(self) }
}



impl<V: Parsable<E>, P: Parsable<E>, E> Parsable<E> for PunctuatedNonEmpty<V, P> {
    type Formatter = PunctNonEmptyFormatter<V::Formatter, P::Formatter>;
    type Error = PunctNonEmptyError<V::Error, P::Error>;

    #[inline]
    fn expects() -> Self::Formatter { PunctNonEmptyFormatter(V::expects(), P::expects()) }

    #[inline]
    fn parse(input: Slice<E>) -> Result<(Self, Slice<E>), NibbleError<Self::Formatter, Self::Error>> {
        // Parse the inner list
        let (inner, rem) = Punctuated::parse(input).map_fmt(|_| Self::expects())?;

        // Assert it exists
        if inner.is_empty() {
            if rem.is_empty() {
                return Err(NibbleError::NotEnough(Self::expects(), Needed::Unknown, input.error_loc()));
            } else {
                return Err(NibbleError::Unmatched(Self::expects(), input.error_loc()));
            }
        }

        // Then just return
        Ok((Self(inner), rem))
    }
}





/***** TESTS *****/
#[cfg(test)]
mod tests {
    use std::convert::Infallible;

    use super::*;
    use crate::loc::Loc;
    use crate::nibble::error::Needed;
    use crate::nibble::parsers::tests::Foo;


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
    fn parse() {
        let input1 = Slice::with_raw_id(0, b"foo,foo,foo");
        let input2 = Slice::with_raw_id(0, b"foo,");
        let input3 = Slice::with_raw_id(0, b"foo");
        let input4 = Slice::with_raw_id(0, b"");
        let input5 = Slice::with_raw_id(0, b",");

        assert_eq!(
            PunctuatedNonEmpty::<Foo, Comma>::parse(input1),
            Ok((
                {
                    let mut punct = PunctuatedNonEmpty::new(Foo(Loc::encapsulate_range(0, ..3)));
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
            PunctuatedNonEmpty::<Foo, Comma>::parse(input2),
            Ok((
                {
                    let mut punct = PunctuatedNonEmpty::new(Foo(Loc::encapsulate_range(0, ..3)));
                    punct.push_punct(Comma(Loc::encapsulate_range(0, 3..4)));
                    punct
                },
                input2.slice(4..)
            ))
        );
        assert_eq!(
            PunctuatedNonEmpty::<Foo, Comma>::parse(input3),
            Ok((PunctuatedNonEmpty::new(Foo(Loc::encapsulate_range(0, ..3))), input3.slice(3..)))
        );
        assert_eq!(
            PunctuatedNonEmpty::<Foo, Comma>::parse(input4),
            Err(NibbleError::NotEnough(PunctNonEmptyFormatter("\"foo\"", "\",\""), Needed::Unknown, Loc::encapsulate_range(0, 0..0)))
        );
        assert_eq!(
            PunctuatedNonEmpty::<Foo, Comma>::parse(input5),
            Err(NibbleError::Unmatched(PunctNonEmptyFormatter("\"foo\"", "\",\""), Loc::encapsulate_range(0, 0..0)))
        );
    }
}

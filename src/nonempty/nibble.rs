//  NIBBLE.rs
//    by Lut99
//
//  Description:
//!   Provides auxillary types for the [`Parsable`] implementation on
//!   [`NonEmpty`].
//

use std::fmt::{Debug, Display, Formatter, Result as FResult};

use super::NonEmpty;
use crate::nibble::error::{NibbleError, ResultExt as _};
use crate::nibble::{Parsable, Slice};


/***** FORMATTERS *****/
/// Defines a formatter for writing [`NonEmpty`]'s expects-string.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NonEmptyFormatter<F>(pub F);

// Formatter
impl<F: Display> Display for NonEmptyFormatter<F> {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> FResult {
        write!(f, "At least one occurrence of ")?;
        Display::fmt(&self.0, f)
    }
}





/***** IMPL *****/
impl<T: Parsable<E>, E> Parsable<E> for NonEmpty<T> {
    type Formatter = NonEmptyFormatter<T::Formatter>;
    type Error = T::Error;

    #[inline(always)]
    fn expects() -> Self::Formatter { NonEmptyFormatter(T::expects()) }

    #[inline]
    fn parse(input: Slice<'_, E>) -> Result<(Self, Slice<'_, E>), NibbleError<Self::Formatter, Self::Error>> {
        // Parse the first element
        let (first, mut rem) = T::parse(input).map_fmt(|_| Self::expects())?;

        // Parse the rest
        let mut res = NonEmpty::new(first);
        while let Some((next, r)) = rem.parse::<T>().transpose().map_err(NibbleError::Error)? {
            // Do some optimized scaling if necessary
            if res.is_empty() {
                res.reserve(4);
            } else if res.len() >= res.capacity() {
                res.reserve(res.len());
            }

            // Then push the item
            res.push(next);
            rem = r;
        }
        Ok((res, rem))
    }
}

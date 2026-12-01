//  BOXED.rs
//    by Lut99
//
//  Description:
//!   Implements [`Parsable`] for [`Box`].
//

use super::super::error::NibbleError;
use super::super::{Parsable, Slice};


/***** LIBRARY *****/
impl<T: Parsable<E>, E> Parsable<E> for Box<T> {
    type Formatter = T::Formatter;
    type Error = T::Error;

    #[inline(always)]
    fn expects() -> Self::Formatter { T::expects() }

    #[inline]
    fn parse(input: Slice<E>) -> Result<(Self, Slice<E>), NibbleError<Self::Formatter, Self::Error>> {
        T::parse(input).map(|(res, rem)| (Box::new(res), rem))
    }
}

//  TUPLES.rs
//    by Lut99
//
//  Description:
//!   Provides auxillary types for the [`Parsable`] implementation on
//!   tuples up to a size of 16.
//

// Modules
mod tys;

// Imports & Exports
pub use tys::*;

use super::super::error::{NibbleError, ResultExt as _};
use super::super::{Parsable, Slice};


/***** LIBRARY *****/
macro_rules! tuple_impl {
    /* Private impl */
    (__impl($no:literal $(, $rem:literal)*)($($prev:literal),*)) => {
        ::paste::paste! {
            impl<$([<T $prev>]: Parsable<E>,)* [<T $no>]: Parsable<E>, E> Parsable<E> for ($([<T $prev>],)* [<T $no>],) {
                type Formatter = [<Formatter $no>]<$(<[<T $prev>] as Parsable<E>>::Formatter,)* <[<T $no>] as Parsable<E>>::Formatter>;
                type Error = [<Error $no>]<$(<[<T $prev>] as Parsable<E>>::Error,)* <[<T $no>] as Parsable<E>>::Error>;

                #[inline(always)]
                fn expects() -> Self::Formatter { [<Formatter $no>]($(<[<T $prev>] as Parsable<E>>::expects(),)* <[<T $no>] as Parsable<E>>::expects()) }

                fn parse(rem: Slice<E>) -> Result<(Self, Slice<E>), NibbleError<Self::Formatter, Self::Error>> {
                    $(
                        let ([<f $prev>], rem) = <[<T $prev>] as Parsable<E>>::parse(rem).map_fmt(|_| Self::expects()).map_nerr(|err| [<Error $no>]::[<Parser $prev>](err))?;
                    )*
                    let ([<f $no>], rem) = <[<T $no>] as Parsable<E>>::parse(rem).map_fmt(|_| Self::expects()).map_nerr(|err| [<Error $no>]::[<Parser $no>](err))?;
                    Ok((($([<f $prev>],)* [<f $no>],), rem))
                }
            }
        }



        // Continue counting to the next tuple
        tuple_impl!(__impl($($rem),*)($($prev,)* $no));
    };
    (__impl()($($prev:literal),*)) => {};


    /* Public interface */
    ($fi:literal $(, $i:literal)* $(,)?) => {
        // Tuples of size 1 are special
        impl<T: Parsable<E>, E> Parsable<E> for (T,) {
            type Formatter = <T as Parsable<E>>::Formatter;
            type Error = <T as Parsable<E>>::Error;

            #[inline(always)]
            fn expects() -> Self::Formatter { <T as Parsable<E>>::expects() }

            #[inline(always)]
            fn parse(rem: Slice<E>) -> Result<(Self, Slice<E>), NibbleError<Self::Formatter, Self::Error>> {
                <T as Parsable<E>>::parse(rem).map(|(res, rem)| ((res,), rem))
            }
        }


        tuple_impl!(__impl($($i),*)($fi));
    };
}
tuple_impl!(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16);





#[cfg(test)]
mod tests {
    use super::super::super::error::Needed;
    use super::super::tests::Foo;
    use super::*;
    use crate::loc::Loc;


    #[test]
    fn tuple1() {
        let input1 = Slice::with_raw_id(0, b"foo");
        let input2 = Slice::with_raw_id(0, b"foofoo");
        let input3 = Slice::with_raw_id(0, b"foofoofoofoo");
        let input4 = Slice::with_raw_id(0, b"afoo");
        let input5 = Slice::with_raw_id(0, b"fo");
        let input6 = Slice::with_raw_id(0, b"");

        type T = (Foo,);
        assert_eq!(T::parse(input1), Ok(((Foo(Loc::encapsulate_range(0, ..3)),), input1.slice(3..))));
        assert_eq!(T::parse(input2), Ok(((Foo(Loc::encapsulate_range(0, ..3)),), input2.slice(3..))));
        assert_eq!(T::parse(input3), Ok(((Foo(Loc::encapsulate_range(0, ..3)),), input3.slice(3..))));
        assert_eq!(T::parse(input4), Err(NibbleError::Unmatched("\"foo\"", Loc::encapsulate_range(0, ..3))));
        assert_eq!(T::parse(input5), Err(NibbleError::NotEnough("\"foo\"", Needed::Bounded(1, 1), Loc::encapsulate_range(0, 2..2))));
        assert_eq!(T::parse(input6), Err(NibbleError::NotEnough("\"foo\"", Needed::Bounded(3, 3), Loc::encapsulate_range(0, 0..0))));
    }

    #[test]
    fn tuple2() {
        let input1 = Slice::with_raw_id(0, b"foo");
        let input2 = Slice::with_raw_id(0, b"foofoo");
        let input3 = Slice::with_raw_id(0, b"foofoofoofoo");
        let input4 = Slice::with_raw_id(0, b"afoo");
        let input5 = Slice::with_raw_id(0, b"fo");
        let input6 = Slice::with_raw_id(0, b"");

        type T = (Foo, Foo);
        assert_eq!(
            T::parse(input1),
            Err(NibbleError::NotEnough(Formatter2("\"foo\"", "\"foo\""), Needed::Bounded(3, 3), Loc::encapsulate_range(0, 3..3)))
        );
        assert_eq!(T::parse(input2), Ok(((Foo(Loc::encapsulate_range(0, ..3)), Foo(Loc::encapsulate_range(0, 3..6))), input2.slice(6..))));
        assert_eq!(T::parse(input3), Ok(((Foo(Loc::encapsulate_range(0, ..3)), Foo(Loc::encapsulate_range(0, 3..6))), input3.slice(6..))));
        assert_eq!(T::parse(input4), Err(NibbleError::Unmatched(Formatter2("\"foo\"", "\"foo\""), Loc::encapsulate_range(0, ..3))));
        assert_eq!(
            T::parse(input5),
            Err(NibbleError::NotEnough(Formatter2("\"foo\"", "\"foo\""), Needed::Bounded(1, 1), Loc::encapsulate_range(0, 2..2)))
        );
        assert_eq!(
            T::parse(input6),
            Err(NibbleError::NotEnough(Formatter2("\"foo\"", "\"foo\""), Needed::Bounded(3, 3), Loc::encapsulate_range(0, 0..0)))
        );
    }

    #[test]
    fn tuple4() {
        let input1 = Slice::with_raw_id(0, b"foo");
        let input2 = Slice::with_raw_id(0, b"foofoo");
        let input3 = Slice::with_raw_id(0, b"foofoofoofoo");
        let input4 = Slice::with_raw_id(0, b"afoo");
        let input5 = Slice::with_raw_id(0, b"fo");
        let input6 = Slice::with_raw_id(0, b"");

        type T = (Foo, Foo, Foo, Foo);
        assert_eq!(
            T::parse(input1),
            Err(NibbleError::NotEnough(
                Formatter4("\"foo\"", "\"foo\"", "\"foo\"", "\"foo\""),
                Needed::Bounded(3, 3),
                Loc::encapsulate_range(0, 3..3)
            ))
        );
        assert_eq!(
            T::parse(input2),
            Err(NibbleError::NotEnough(
                Formatter4("\"foo\"", "\"foo\"", "\"foo\"", "\"foo\""),
                Needed::Bounded(3, 3),
                Loc::encapsulate_range(0, 6..6)
            ))
        );
        assert_eq!(
            T::parse(input3),
            Ok((
                (
                    Foo(Loc::encapsulate_range(0, ..3)),
                    Foo(Loc::encapsulate_range(0, 3..6)),
                    Foo(Loc::encapsulate_range(0, 6..9)),
                    Foo(Loc::encapsulate_range(0, 9..12))
                ),
                input3.slice(12..)
            ))
        );
        assert_eq!(
            T::parse(input4),
            Err(NibbleError::Unmatched(Formatter4("\"foo\"", "\"foo\"", "\"foo\"", "\"foo\""), Loc::encapsulate_range(0, ..3)))
        );
        assert_eq!(
            T::parse(input5),
            Err(NibbleError::NotEnough(
                Formatter4("\"foo\"", "\"foo\"", "\"foo\"", "\"foo\""),
                Needed::Bounded(1, 1),
                Loc::encapsulate_range(0, 2..2)
            ))
        );
        assert_eq!(
            T::parse(input6),
            Err(NibbleError::NotEnough(
                Formatter4("\"foo\"", "\"foo\"", "\"foo\"", "\"foo\""),
                Needed::Bounded(3, 3),
                Loc::encapsulate_range(0, 0..0)
            ))
        );
    }

    #[test]
    fn tuple16() {
        // Since tuples don't implement `Debug` etc up to this size (lol), let's instead just test
        // for whether it is implemented
        fn assert_parsable<T: Parsable<E>, E>() {}

        assert_parsable::<(Foo, Foo, Foo, Foo, Foo, Foo, Foo, Foo, Foo, Foo, Foo, Foo, Foo, Foo, Foo, Foo), u8>();
    }
}

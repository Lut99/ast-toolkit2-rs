//  SEQUENCES.rs
//    by Lut99
//
//  Description:
//!   Implements all formatters- and errors for the long sequence/branch
//!   parsers.
//

use std::error::Error;
use std::fmt::{Display, Formatter, Result as FResult};

use crate::diag::{Diag, Diagnostic};
use crate::loc::{Loc, Located};


/***** LIBRARY *****/
macro_rules! seq_fmt_impl {
    /* Impl */
    (__impl($no:literal $(, $rem:literal)*)($($prev:literal),*)) => {
        // Do everything first
        ::paste::paste! {
            #[doc = concat!("Defines a formatter for a sequence of ", stringify!($no), " parsers.")]
            #[derive(Clone, Copy, Debug, Eq, PartialEq)]
            pub struct [<SeqFormatter $no>]<$([<F $prev>],)* [<F $no>]>(
                $(
                    #[doc = concat!("Formatter for parser at position ", stringify!($prev), ".")]
                    pub [<F $prev>],
                )*
                #[doc = concat!("Formatter for parser at position ", stringify!($no), ".")]
                pub [<F $no>],
            );

            // Traits
            impl<$([<F $prev>]: Display,)* [<F $no>]: Display> Display for [<SeqFormatter $no>]<$([<F $prev>],)* [<F $no>]> {
                #[inline]
                fn fmt(&self, f: &mut Formatter<'_>) -> FResult {
                    let Self($([<f $prev>],)* [<f $no>]) = self;
                    $(
                        Display::fmt([<f $prev>], f)?;
                        ::std::write!(f, ", then ")?;
                    )*
                    Display::fmt([<f $no>], f)
                }
            }
        }

        // Then do one level less
        seq_fmt_impl!(__impl($($rem),*)($($prev,)* $no));
    };
    (__impl()($($prev:literal),*)) => {};


    /* Public interface */
    ($fi:literal $(, $i:literal)* $(,)?) => {
        seq_fmt_impl!(__impl($($i),*)($fi));
    };
}
seq_fmt_impl!(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16);



macro_rules! branch_fmt_impl {
    /* Impl */
    (__impl($no:literal $(, $rem:literal)*)($($prev:literal),*)) => {
        // Do everything first
        ::paste::paste! {
            #[doc = concat!("Defines a formatter for a branch of ", stringify!($no), " parsers.")]
            #[derive(Clone, Copy, Debug, Eq, PartialEq)]
            pub struct [<BranchFormatter $no>]<$([<F $prev>],)* [<F $no>]>(
                $(
                    #[doc = concat!("Formatter for parser at branch ", stringify!($prev), ".")]
                    pub [<F $prev>],
                )*
                #[doc = concat!("Formatter for parser at branch ", stringify!($no), ".")]
                pub [<F $no>],
            );

            // Traits
            impl<$([<F $prev>]: Display,)* [<F $no>]: Display> Display for [<BranchFormatter $no>]<$([<F $prev>],)* [<F $no>]> {
                #[inline]
                fn fmt(&self, f: &mut Formatter<'_>) -> FResult {
                    let Self($([<f $prev>],)* [<f $no>]) = self;
                    $(
                        Display::fmt([<f $prev>], f)?;
                        ::std::write!(f, ", then ")?;
                    )*
                    Display::fmt([<f $no>], f)
                }
            }
        }

        // Then do one level less
        branch_fmt_impl!(__impl($($rem),*)($($prev,)* $no));
    };
    (__impl()($($prev:literal),*)) => {};


    /* Public interface */
    ($fi:literal $(, $i:literal)* $(,)?) => {
        branch_fmt_impl!(__impl($($i),*)($fi));
    };
}
branch_fmt_impl!(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16);



macro_rules! error_impl {
    /* Impl */
    (__impl($no:literal $(, $rem:literal)*)($($prev:literal),*)) => {
        // Do everything first
        ::paste::paste! {
            #[doc = concat!("Defines an error for parsing a sequence or branch of ", stringify!($no), " parsers.")]
            #[derive(Debug, Eq, PartialEq)]
            pub enum [<Error $no>]<$([<E $prev>],)* [<E $no>]> {
                $(
                    #[doc = concat!("Parser at position ", stringify!($prev), " failed.")]
                    [<Parser $prev>]([<E $prev>]),
                )*
                #[doc = concat!("Parser at position ", stringify!($no), " failed.")]
                [<Parser $no>]([<E $no>]),
            }

            // Traits
            impl<$([<E $prev>]: Display,)* [<E $no>]: Display> Display for [<Error $no>]<$([<E $prev>],)* [<E $no>]> {
                #[inline]
                fn fmt(&self, f: &mut Formatter<'_>) -> FResult {
                    match self {
                        $(Self::[<Parser $prev>](err) => Display::fmt(err, f),)*
                        Self::[<Parser $no>](err) => Display::fmt(err, f),
                    }
                }
            }
            impl<$([<E $prev>]: Error,)* [<E $no>]: Error> Error for [<Error $no>]<$([<E $prev>],)* [<E $no>]> {
                #[inline]
                fn source(&self) -> Option<&(dyn 'static + Error)> {
                    match self {
                        $(Self::[<Parser $prev>](err) => err.source(),)*
                        Self::[<Parser $no>](err) => err.source(),
                    }
                }
            }
            impl<$([<E $prev>]: Located,)* [<E $no>]: Located> Located for [<Error $no>]<$([<E $prev>],)* [<E $no>]> {
                #[inline]
                fn loc(&self) -> Loc {
                    match self {
                        $(Self::[<Parser $prev>](err) => err.loc(),)*
                        Self::[<Parser $no>](err) => err.loc(),
                    }
                }
            }
            impl<EL, $([<E $prev>]: Diagnostic<EL>,)* [<E $no>]: Diagnostic<EL>> Diagnostic<EL> for [<Error $no>]<$([<E $prev>],)* [<E $no>]> {
                #[inline]
                fn as_diag(&self) -> Diag<EL> {
                    match self {
                        $(Self::[<Parser $prev>](err) => err.as_diag(),)*
                        Self::[<Parser $no>](err) => err.as_diag(),
                    }
                }
            }
        }

        // Then do one level less
        error_impl!(__impl($($rem),*)($($prev,)* $no));
    };
    (__impl()($($prev:literal),*)) => {};


    /* Public interface */
    ($fi:literal $(, $i:literal)* $(,)?) => {
        error_impl!(__impl($($i),*)($fi));
    };
}
error_impl!(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16);

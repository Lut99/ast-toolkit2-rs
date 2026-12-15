//  SEQUENCES.rs
//    by Lut99
//
//  Description:
//!   Implements all formatters- and errors for the long sequence/branch
//!   parsers.
//

use std::fmt::{Display, Formatter, Result as FResult};


/***** LIBRARY *****/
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

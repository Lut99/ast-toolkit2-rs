//  MACROS.rs
//    by Lut99
//
//  Description:
//!   Defines formatters, errors and other (public) stuff referred to in
//!   macros.
//

use std::error;
use std::fmt::{Display, Formatter, Result as FResult};
use std::sync::LazyLock;

use regex::bytes::Regex;


/***** GLOBALS *****/
/// A special regular expression that is used, by default, to match whitespace.
///
/// Regex: `^\s`.
#[cfg(feature = "regex-unicode")]
pub static WHITESPACE_REGEX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s+").unwrap());
#[cfg(not(feature = "regex-unicode"))]
pub static WHITESPACE_REGEX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[[:space:]]+").unwrap());





/***** ERRORS *****/
/// Defines errors when using `#[parse(try_as = ...)]` in the
/// [`Parsable`](derive@super::super::Parsable) derivation macro.
#[cfg(feature = "proc-macros")]
#[derive(Debug, Eq, PartialEq)]
pub enum TryAsError<E1, E2> {
    /// The parsing failed.
    Parse(E1),
    /// The conversion failed.
    TryFrom(E2),
}

// Traits
impl<E1: Display, E2: Display> Display for TryAsError<E1, E2> {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> FResult {
        match self {
            Self::Parse(err) => Display::fmt(err, f),
            Self::TryFrom(err) => Display::fmt(err, f),
        }
    }
}
impl<E1: error::Error, E2: error::Error> error::Error for TryAsError<E1, E2> {
    #[inline]
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        match self {
            Self::Parse(err) => error::Error::source(err),
            Self::TryFrom(err) => error::Error::source(err),
        }
    }
}



macro_rules! seq_fmt_impl {
    /* Private methods */
    (__rev($fi:literal $(,$i:literal)*) -> ($($bck:literal),*)) => {
        seq_fmt_impl!(__rev($($i),*) -> ($fi $(,$bck)*));
    };
    (__rev() -> ($($bck:literal),*)) => {
        seq_fmt_impl!(__impl($($bck),*));
    };


    /* Impl */
    (__impl($no:literal $(,$rem:literal)*)) => {
        // Do everything first
        ::paste::paste! {
            #[doc = concat!("Defines an formatter for generating an expects-string for a sequence of ", stringify!($no), " parser(s).")]
            #[derive(Debug, Eq, PartialEq)]
            pub struct [<SeqFormatter $no>]<[<F $no>] $(,[<F $rem>])*> (
                #[doc = concat!("The expects-string for the formatter of the parser at position ", stringify!($no), ".")]
                [<F $no>],
                $(
                    #[doc = concat!("The expects-string for the formatter of the parser at position ", stringify!($rem), ".")]
                    [<F $rem>],
                )*
            );

            // Traits
            impl<[<F $no>]: Display $(,[<F $rem>]: Display)*> Display for [<SeqFormatter $no>]<[<F $no>] $(,[<F $rem>])*> {
                #[inline]
                fn fmt(&self, f: &mut Formatter<'_>) -> FResult {
                    let Self([<f $no>] $(,[<f $rem>])*) = self;
                    Display::fmt([<f $no>], f)?;
                    $(
                        write!(f, ", then ")?;
                        Display::fmt([<f $rem>], f)?;
                    )*
                    Ok(())
                }
            }
        }

        // Then do one level less
        seq_fmt_impl!(__impl($($rem),*));
    };
    (__impl()) => {};


    /* Public interface */
    ($($i:literal),* $(,)?) => {
        seq_fmt_impl!(__rev($($i),*) -> ());
    };
}
seq_fmt_impl!(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16);



macro_rules! branch_fmt_impl {
    /* Private methods */
    (__rev($fi:literal $(,$i:literal)*) -> ($($bck:literal),*)) => {
        branch_fmt_impl!(__rev($($i),*) -> ($fi $(,$bck)*));
    };
    (__rev() -> ($($bck:literal),*)) => {
        branch_fmt_impl!(__impl($($bck),*));
    };


    /* Impl */
    (__impl($no:literal $(,$rem:literal)*)) => {
        // Do everything first
        ::paste::paste! {
            #[doc = concat!("Defines an formatter for generating an expects-string for a branch of ", stringify!($no), " parser(s).")]
            #[derive(Debug, Eq, PartialEq)]
            pub struct [<BranchFormatter $no>]<[<F $no>] $(,[<F $rem>])*> (
                #[doc = concat!("The expects-string for the formatter of the parser at branch ", stringify!($no), ".")]
                [<F $no>],
                $(
                    #[doc = concat!("The expects-string for the formatter of the parser at branch ", stringify!($rem), ".")]
                    [<F $rem>],
                )*
            );

            // Traits
            impl<[<F $no>]: Display $(,[<F $rem>]: Display)*> Display for [<BranchFormatter $no>]<[<F $no>] $(,[<F $rem>])*> {
                #[inline]
                fn fmt(&self, f: &mut Formatter<'_>) -> FResult {
                    let Self([<f $no>] $(,[<f $rem>])*) = self;
                    Display::fmt([<f $no>], f)?;
                    $(
                        write!(f, ", or ")?;
                        Display::fmt([<f $rem>], f)?;
                    )*
                    Ok(())
                }
            }
        }

        // Then do one level less
        branch_fmt_impl!(__impl($($rem),*));
    };
    (__impl()) => {};


    /* Public interface */
    ($($i:literal),* $(,)?) => {
        branch_fmt_impl!(__rev($($i),*) -> ());
    };
}
branch_fmt_impl!(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16);



macro_rules! error_impl {
    /* Private methods */
    // Swap until...
    (__rev($fi:literal $(, $i:literal)*) -> ($($rev:literal),*)) => {
        error_impl!(__rev($($i),*) -> ($fi $(,$rev)*));
    };
    (__rev() -> ($($rev:literal),*)) => {
        error_impl!(__impl($($rev),*));
    };


    /* Impl */
    (__impl($fi:literal $(, $i:literal)*)) => {
        // Do everything first
        ::paste::paste! {
            #[doc = concat!("Defines an error for parsing a sequence or branch of ", stringify!($fi), " parser(s).")]
            #[derive(Debug, Eq, PartialEq)]
            pub enum [<Error $fi>]<[<E $fi>] $(, [<E $i>])*> {
                #[doc = concat!("Parser at position ", stringify!($fi), " failed.")]
                [<Parser $fi>]([<E $fi>]),
                $(
                    #[doc = concat!("Parser at position ", stringify!($i), " failed.")]
                    [<Parser $i>]([<E $i>]),
                )*
            }

            // Traits
            impl<[<E $fi>]: Display $(,[<E $i>]: Display)*> Display for [<Error $fi>]<[<E $fi>] $(, [<E $i>])*> {
                #[inline]
                fn fmt(&self, f: &mut Formatter<'_>) -> FResult {
                    match self {
                        Self::[<Parser $fi>](err) => Display::fmt(err, f),
                        $(Self::[<Parser $i>](err) => Display::fmt(err, f),)*
                    }
                }
            }
            impl<[<E $fi>]: error::Error $(,[<E $i>]: error::Error)*> error::Error for [<Error $fi>]<[<E $fi>] $(, [<E $i>])*> {
                #[inline]
                fn source(&self) -> Option<&(dyn 'static + error::Error)> {
                    match self {
                        Self::[<Parser $fi>](err) => err.source(),
                        $(Self::[<Parser $i>](err) => err.source(),)*
                    }
                }
            }
        }

        // Then do one level less
        error_impl!(__impl($($i),*));
    };
    (__impl()) => {};


    /* Public interface */
    ($($i:literal),* $(,)?) => {
        error_impl!(__rev($($i),*) -> ());
    };
}
error_impl!(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16);

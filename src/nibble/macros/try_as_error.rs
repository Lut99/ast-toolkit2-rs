//  TRY AS ERROR.rs
//    by Lut99
//
//  Description:
//!   Implements the [`TryAsError`] used in some derived parsers.
//


use std::error::Error;
use std::fmt::{Display, Formatter, Result as FResult};

use crate::loc::Loc;


/***** LIBRARY *****/
/// Defines errors when using `#[parse(try_as = ...)]` in the
/// [`Parsable`](derive@super::super::Parsable) derivation macro.
#[derive(Debug, Eq, PartialEq)]
pub enum TryAsError<E1, E2> {
    /// The parsing failed.
    Parse(E1),
    /// The conversion failed.
    TryFrom((E2, Loc)),
}

// Traits
impl<E1: Display, E2: Display> Display for TryAsError<E1, E2> {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> FResult {
        match self {
            Self::Parse(err) => Display::fmt(err, f),
            Self::TryFrom((err, _)) => Display::fmt(err, f),
        }
    }
}
impl<E1: Error, E2: Error> Error for TryAsError<E1, E2> {
    #[inline]
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Parse(err) => Error::source(err),
            Self::TryFrom((err, _)) => Error::source(err),
        }
    }
}

#[cfg(feature = "diag")]
impl<E1: crate::diag::Diagnostic<E>, E2: Display, E> crate::diag::Diagnostic<E> for TryAsError<E1, E2> {
    #[inline]
    fn into_diag(self) -> crate::diag::Diag<E> {
        use crate::diag::{Annotation, Severity, Theme};

        match self {
            Self::Parse(e) => e.into_diag(),
            Self::TryFrom((e, loc)) => crate::diag::Diag {
                theme:  Theme::PLAIN,
                sev:    Severity::Error,
                code:   None,
                msg:    e.to_string(),
                notes:  Vec::new(),
                annots: vec![Annotation::error(loc)],
            },
        }
    }
}

//  PARSE ERROR.rs
//    by Lut99
//
//  Description:
//!   Provides the [`ParseError`].
//

use std::error::Error;
use std::fmt::{Display, Formatter, Result as FResult};

use crate::diag::{Annotation, Diag, Diagnostic, Severity, Theme};
use crate::loc::{Loc, Located};


/***** LIBRARY *****/
/// Wraps any [`Error`] to make it usable as a [`Parsable`](super::super::Parsable) error.
#[derive(Debug, Eq, PartialEq)]
pub struct ParseError<E>(pub E, pub Loc);

// Std error
impl<E: Display> Display for ParseError<E> {
    #[inline(always)]
    fn fmt(&self, f: &mut Formatter<'_>) -> FResult { Display::fmt(&self.0, f) }
}
impl<E: Error> Error for ParseError<E> {
    #[inline(always)]
    fn source(&self) -> Option<&(dyn Error + 'static)> { Error::source(&self.0) }
}

// Nibble error
impl<E> Located for ParseError<E> {
    #[inline(always)]
    fn loc(&self) -> Loc { self.1 }
}
impl<E: Display, D> Diagnostic<D> for ParseError<E> {
    #[inline]
    fn as_diag(&self) -> Diag<D> {
        Diag {
            theme:  Theme::PLAIN,
            sev:    Severity::Error,
            code:   None,
            msg:    self.to_string(),
            notes:  Vec::new(),
            annots: vec![Annotation::error(self.1)],
        }
    }
}

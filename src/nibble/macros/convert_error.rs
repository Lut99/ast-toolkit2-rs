//  CONVERT ERROR.rs
//    by Lut99
//
//  Description:
//!   Defines an error for literal conversion.
//

use std::error::Error;
use std::fmt::{Display, Formatter, Result as FResult};

use crate::diag::{Annotation, Diag, Diagnostic, Severity, Theme};
use crate::loc::{Loc, Located};


/***** LIBRARY *****/
#[derive(Debug, Eq, PartialEq)]
pub struct ConvertError<E>(pub E, pub Loc);
impl<E: Display> Display for ConvertError<E> {
    #[inline(always)]
    fn fmt(&self, f: &mut Formatter<'_>) -> FResult { Display::fmt(&self.0, f) }
}
impl<E: Error> Error for ConvertError<E> {
    #[inline(always)]
    fn source(&self) -> Option<&(dyn Error + 'static)> { Error::source(&self.0) }
}
impl<E: Display, EL> Diagnostic<EL> for ConvertError<E> {
    #[inline]
    fn as_diag(&self) -> Diag<EL> {
        Diag {
            theme:  Theme::PLAIN,
            sev:    Severity::Error,
            code:   None,
            msg:    self.0.to_string(),
            notes:  Vec::new(),
            annots: vec![Annotation::error(self.1)],
        }
    }
}
impl<E> Located for ConvertError<E> {
    #[inline(always)]
    fn loc(&self) -> Loc { self.1 }
}

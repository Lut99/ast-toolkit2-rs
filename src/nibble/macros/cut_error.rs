//  CUT ERROR.rs
//    by Lut99
//
//  Description:
//!   Defines an error thrown when a branch is cut.
//

use std::error::Error;
use std::fmt::{Debug, Display, Formatter, Result as FResult};

use crate::nibble::NibbleError;


/***** LIBRARY *****/
#[derive(Debug, Eq, PartialEq)]
pub struct CutError<F, E>(pub NibbleError<F, E>);
impl<F: Display, E: Display> Display for CutError<F, E> {
    #[inline(always)]
    fn fmt(&self, f: &mut Formatter<'_>) -> FResult { Display::fmt(&self.0, f) }
}
impl<F: Debug + Display, E: Error> Error for CutError<F, E> {
    #[inline(always)]
    fn source(&self) -> Option<&(dyn Error + 'static)> { Error::source(&self.0) }
}
#[cfg(feature = "diag")]
impl<F: Display, E: crate::diag::Diagnostic<E2> + Display, E2> crate::diag::Diagnostic<E2> for CutError<F, E> {
    #[inline]
    fn into_diag(self) -> crate::diag::Diag<E2> { self.0.into_diag() }
}

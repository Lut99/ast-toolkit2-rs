//  DYNAMIC ERROR.rs
//    by Lut99
//
//  Description:
//!   Implements an error that does type erasure.
//

use std::error::Error;
use std::fmt::{Debug, Display, Formatter, Result as FResult};

use crate::diag::{Diag, Diagnostic};
use crate::loc::{Loc, Located};


/***** HELPERS *****/
pub trait DiagnosticLocatedError<E>: Diagnostic<E> + Error + Located {}
impl<T: Diagnostic<E> + Error + Located, E> DiagnosticLocatedError<E> for T {}





/***** LIBRARY *****/
/// Defines an error that is type-erased.
///
/// It is literally a wrapper around [`Box`] for `dyn Error`, except that that doesn't implement
/// [`Error`] because it isn't size. A shame.
///
/// Through nothing short of "magic", this type also implements [`PartialEq`] for convenient
/// debugging.
///
/// # Note
/// The listed [`DiagnosticLocatedError`] trait is derived for any type for which holds
/// [`Diagnostic`], [`Error`] and [`Located`].
pub struct DynError<E>(pub Box<dyn 'static + DiagnosticLocatedError<E>>);
impl<E> DynError<E> {
    /// Constructor for the DynError.
    #[inline(always)]
    pub fn new(err: impl 'static + Diagnostic<E> + Error + Located) -> Self { Self(Box::new(err)) }
}
impl<E> Debug for DynError<E> {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> FResult { Debug::fmt(&self.0, f) }
}
impl<E> Display for DynError<E> {
    #[inline(always)]
    fn fmt(&self, f: &mut Formatter<'_>) -> FResult { Display::fmt(&self.0, f) }
}
impl<E> PartialEq for DynError<E> {
    /// NOTE: Compares by equality of debug string.
    #[inline(always)]
    fn eq(&self, other: &Self) -> bool { format!("{:?}", self.0) == format!("{:?}", other.0) }
    /// NOTE: Compares by equality of debug string.
    #[inline(always)]
    fn ne(&self, other: &Self) -> bool { format!("{:?}", self.0) != format!("{:?}", other.0) }
}
impl<E> Error for DynError<E> {
    #[inline(always)]
    fn source(&self) -> Option<&(dyn Error + 'static)> { self.0.source() }
}
impl<E> Located for DynError<E> {
    #[inline(always)]
    fn loc(&self) -> Loc { self.0.loc() }
}
impl<E> Diagnostic<E> for DynError<E> {
    #[inline]
    fn as_diag(&self) -> Diag<E> { self.0.as_diag() }
}

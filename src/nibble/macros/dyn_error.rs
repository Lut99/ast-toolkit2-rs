//  DYNAMIC ERROR.rs
//    by Lut99
//
//  Description:
//!   Implements an error that does type erasure.
//

use std::any::Any;
use std::error::Error;
use std::fmt::{Display, Formatter, Result as FResult};


/***** HELPERS *****/
/// Special trait wrapping [`PartialEq`] but for dynamic objects.
trait DynEq {
    fn as_any(&self) -> &dyn Any;

    fn dyn_eq(&self, other: &dyn DynEq) -> bool;
    fn dyn_ne(&self, other: &dyn DynEq) -> bool;
}
impl<T: 'static + PartialEq> DynEq for T {
    #[inline(always)]
    fn as_any(&self) -> &dyn Any { self }

    #[inline]
    fn dyn_eq(&self, other: &dyn DynEq) -> bool {
        let other = (*other).as_any();
        let Some(other) = other.downcast_ref::<T>() else { return false };
        self.eq(other)
    }

    #[inline]
    fn dyn_ne(&self, other: &dyn DynEq) -> bool {
        let other = other.as_any();
        let Some(other) = other.downcast_ref::<T>() else { return false };
        self.eq(other)
    }
}





/***** LIBRARY *****/
/// Defines an error that is type-erased.
///
/// It is literally a wrapper around [`Box`] for `dyn Error`, except that that doesn't implement
/// [`Error`] because it isn't size. A shame.
///
/// Through nothing short of magic, this type also implements [`PartialEq`] for convenient
/// debugging.
#[derive(Debug)]
pub struct DynError(pub Box<dyn 'static + Error>);
impl DynError {
    /// Constructor for the DynError.
    #[inline(always)]
    pub fn new(err: impl 'static + Error) -> Self { Self(Box::new(err)) }
}
impl Display for DynError {
    #[inline(always)]
    fn fmt(&self, f: &mut Formatter<'_>) -> FResult { self.0.fmt(f) }
}
impl PartialEq for DynError {
    #[inline(always)]
    fn eq(&self, other: &Self) -> bool { self.dyn_eq(other) }
    #[inline(always)]
    fn ne(&self, other: &Self) -> bool { self.dyn_ne(other) }
}
impl Error for DynError {
    #[inline(always)]
    fn source(&self) -> Option<&(dyn Error + 'static)> { self.0.source() }
}

//  DYNAMIC ERROR.rs
//    by Lut99
//
//  Description:
//!   Implements an error that does type erasure.
//

use std::error::Error;
use std::fmt::{Display, Formatter, Result as FResult};


/***** LIBRARY *****/
/// Defines an error that is type-erased.
///
/// It is literally a wrapper around [`Box`] for `dyn Error`, except that that doesn't implement
/// [`Error`] because it isn't size. A shame.
///
/// Through nothing short of "magic", this type also implements [`PartialEq`] for convenient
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
    fn eq(&self, other: &Self) -> bool { format!("{:?}", self.0) == format!("{:?}", other.0) }
    #[inline(always)]
    fn ne(&self, other: &Self) -> bool { format!("{:?}", self.0) != format!("{:?}", other.0) }
}
impl Error for DynError {
    #[inline(always)]
    fn source(&self) -> Option<&(dyn Error + 'static)> { self.0.source() }
}

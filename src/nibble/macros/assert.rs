//  ASSERT.rs
//    by Lut99
//
//  Description:
//!   Some assertations used in the macros.
//

use super::super::Parsable;


/***** LIBRARY *****/
/// Only compiles if `T` is [`Parsable`] with [`Parsable::Error`] the
/// [never type](std::convert::Infallible).
pub fn assert_infallible<T: Parsable<E, Error = !>, E>() {}

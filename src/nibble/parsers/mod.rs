//  STD.rs
//    by Lut99
//
//  Description:
//!   Defines a "standard library" of parsers for nibble.
//!
//!   This includes both [`Parsable`](super::Parsable) implementations for
//!   [`std`] types, as well as extra wrappers that modify how you parse their
//!   contents ("combinators").
//

// The modules doing the implementations
pub mod atleast;
mod boxed;
pub mod option;
pub mod tests;
pub mod tuples;
pub mod vec;

// Exports
pub use atleast::AtLeast;

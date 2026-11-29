//  AUXILLARY.rs
//    by Lut99
//
//  Description:
//!   Defines auxillary types needed to generate `Parsable`.
//

// Modules
pub mod err;
pub mod fmt;
mod info;
pub mod tys;
mod utils;

// Re-exports
pub use err::{Err, ErrInfo};
pub use fmt::{Fmt, FmtInfo};
pub use info::*;
pub use utils::*;

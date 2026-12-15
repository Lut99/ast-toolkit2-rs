//  LIB.rs
//    by Lut99
//
//  Description:
//!   TODO
//

// Declare the modules
#[cfg(feature = "diag")]
pub mod diag;
// #[cfg(feature = "init")]
// pub mod init;
#[cfg(feature = "loc")]
pub mod loc;
#[cfg(feature = "nibble")]
pub mod nibble;
#[cfg(feature = "nonempty")]
pub mod nonempty;
#[cfg(feature = "print")]
pub mod print;
#[cfg(feature = "punct")]
pub mod punct;
#[cfg(feature = "sources")]
pub mod sources;
#[cfg(feature = "tree")]
pub mod tree;
#[cfg(feature = "visit")]
pub mod visit;

/// Represents all the interfaces that are often used when working with the AST-toolkit and are
/// thus useful to "import by default".
pub mod prelude {
    // #[cfg(feature = "init")]
    // pub use super::init::prelude::*;
    #[cfg(feature = "loc")]
    pub use super::loc::prelude::*;
    #[cfg(feature = "nibble")]
    pub use super::nibble::prelude::*;
    #[cfg(feature = "print")]
    pub use super::print::prelude::*;
    #[cfg(feature = "punct")]
    pub use super::punct::prelude::*;
    #[cfg(feature = "tree")]
    pub use super::tree::prelude::*;
    #[cfg(feature = "visit")]
    pub use super::visit::prelude::*;
}

/// Represents re-exports of macros.
#[cfg(feature = "macros")]
pub mod macros {
    #[cfg(feature = "decl-macros")]
    pub use ast_toolkit2_decl_macros::*;
    #[cfg(feature = "proc-macros")]
    pub use ast_toolkit2_proc_macros::*;
}

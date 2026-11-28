//  MOD.rs
//    by Lut99
//
//  Description:
//!   Defines the absolute core interfaces for the AST-toolkit.
//!
//!   Essentially, this gives you the handles to talk about AST's generically:
//!   - The [`Node`] defines any node in the tree, be it branches or leaves;
//!   - The [`NonTerm`] defines branches in the tree, i.e., nodes made up of
//!     other nodes. Very usually, these are extremely derivable; and
//!   - The [`Term`] defines leaves in the tree, i.e., elementary concepts
//!     (think literals or identifiers). Very usually, these require a bit more
//!     detailled work.
//

// Modules
mod impls;

// Imports & Exports
use std::cell::{Ref, RefMut};
use std::rc::Rc;
use std::sync::{Arc, MutexGuard, RwLockReadGuard, RwLockWriteGuard};

#[cfg(feature = "proc-macros")]
pub use ast_toolkit2_proc_macros::Node;

use crate::loc::Located;

/// Shorthand for including all the traits of this crate.
pub mod prelude {
    pub use super::Node;
}


/***** HELPER MACROS *****/
/// Does pointer-like implementations for [`Node`].
macro_rules! node_ptr_impl {
    (__impl) => {};

    ('a, $ty:ty) => {
        impl<'a, T: ?Sized + Node> Node for $ty {
            node_ptr_impl!(__impl);
        }
    };
    ($ty:ty) => {
        impl<T: ?Sized + Node> Node for $ty {
            node_ptr_impl!(__impl);
        }
    };
}





/***** INTERFACE *****/
/// Defines a generic node in your AST.
pub trait Node: Located {}

// Pointer-like impls
node_ptr_impl!('a, &'a T);
node_ptr_impl!('a, &'a mut T);
node_ptr_impl!(Box<T>);
node_ptr_impl!(Rc<T>);
node_ptr_impl!(Arc<T>);
node_ptr_impl!('a, Ref<'a, T>);
node_ptr_impl!('a, RefMut<'a, T>);
node_ptr_impl!('a, MutexGuard<'a, T>);
node_ptr_impl!('a, RwLockReadGuard<'a, T>);
node_ptr_impl!('a, RwLockWriteGuard<'a, T>);

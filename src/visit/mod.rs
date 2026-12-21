//  MOD.rs
//    by Lut99
//
//  Description:
//!   Defines traits used for traversing a tree.
//!
//!   The traversion is done statically, but through dynamic objects instead of
//!   real objects. Why this is the case
//!   [is a long discussion](https://github.com/Lut99/ast-toolkit2-rs/issues/2),
//!   but suffice to say that it's the best solution.
//!
//!   Like other traits in this library, a
//!   [`Visit`](derive@Visit)/[`VisitMut`](derive@VisitMut)/
//!   [`VisitOwned`](derive@VisitOwned) derive macro exists.
//

// Modules
mod composable;
mod impls;
mod replace_with;

// Imports & Exports
use std::any::Any;
use std::rc::Rc;
use std::sync::Arc;

#[cfg(feature = "decl-macros")]
pub use ast_toolkit2_decl_macros::{group, group_mut, visitor_impl, visitor_mut_impl};
#[cfg(feature = "proc-macros")]
pub use ast_toolkit2_proc_macros::{Visit, VisitMut};
pub use composable::{Composable, Initializable};
pub use replace_with::ReplaceWith;

/// Shorthand for including all the traits of this crate.
pub mod prelude {
    pub use super::{Composable, Downcastable, DowncastableMut, Group, GroupMut, Initializable, ReplaceWith, Visit, VisitMut};
}

/// Private macro stuff, like re-exports of external crates.
#[cfg(feature = "decl-macros")]
#[doc(hidden)]
pub mod __private {
    pub use paste::paste;
}


/***** HELPER MACROS *****/
macro_rules! visit_ptr_impl {
    ($ty:ty) => {
        impl<T: Visit> Visit for $ty {
            #[inline(always)]
            fn visit<V: Visitor>(&self, visitor: &mut V) -> V::Result {
                // NOTE: Don't forget to alternate, or the visitor won't get the chance to catch the
                // nested value!
                visitor.visit::<T>(self)
            }
        }
    };
}





/***** INTERFACES *****/
/// Allows something to be downcasted to something else.
///
/// You probably won't have to interact with this trait yourself if you're using the macros
/// provided with this crate.
pub trait Downcastable: 'static {
    /// Returns `self` downcasted as `T` through [`Any`].
    ///
    /// You probably won't have to interact with this method yourself if you're using the macros
    /// provided with this crate.
    fn as_t<T: 'static>(&self) -> Option<&T>;
}

// Blanket impls
impl<A: 'static> Downcastable for A {
    #[inline(always)]
    fn as_t<T: 'static>(&self) -> Option<&T> { (self as &dyn Any).downcast_ref::<T>() }
}



/// Allows something to be downcasted to something else, mutably.
///
/// You probably won't have to interact with this trait yourself if you're using the macros
/// provided with this crate.
pub trait DowncastableMut: 'static {
    /// Returns `self` downcasted as `T` through [`Any`], mutably.
    ///
    /// You probably won't have to interact with this method yourself if you're using the macros
    /// provided with this crate.
    fn as_t_mut<T: 'static>(&mut self) -> Option<&mut T>;
}

// Blanket impls
impl<A: 'static> DowncastableMut for A {
    #[inline(always)]
    fn as_t_mut<T: 'static>(&mut self) -> Option<&mut T> { (self as &mut dyn Any).downcast_mut::<T>() }
}



/// Marks an enum as representing a group of nodes in your AST read-only.
///
/// This enum does not live in your AST itself, but instead, it can be used when e.g.
/// [`Visit`]ing, to target a hardcoded set of nodes.
pub trait Group<'a>: Sized {
    /// Attempts to "upcast" the given dynamic pointer to a node to group-pointer.
    ///
    /// Sounds rather technical, but its use is to attempt to see if a node is part of this group.
    /// If it is, then it is returned as an element of 'self'.
    ///
    /// # Arguments
    /// - `node`: An generic `N`ode who might be any subtype. Use [`Node::as_t()`] to attempt to
    ///   cast the node to a specific type.
    ///
    /// # Returns
    /// A new instance of `Self` if `node` was part of it, or else [`None`].
    fn as_group<N: Downcastable>(node: &'a N) -> Option<Self>;
}



/// Marks an enum as representing a group of nodes in your AST mutably.
///
/// This enum does not live in your AST itself, but instead, it can be used when e.g.
/// [`Visit`](crate::visit::Visit)ing, to target a hardcoded set of nodes.
pub trait GroupMut<'a>: Sized {
    /// Attempts to "upcast" the given dynamic pointer to a node to group-pointer.
    ///
    /// Sounds rather technical, but its use is to attempt to see if a node is part of this group.
    /// If it is, then it is returned as an element of 'self'.
    ///
    /// # Arguments
    /// - `node`: An generic `N`ode who might be any subtype. Use [`NodeMut::as_t_mut()`] to
    ///   attempt to cast the node to a specific type.
    ///
    /// # Returns
    /// A new instance of `Self` if `node` was part of it, or else [`None`].
    fn as_group_mut<N: DowncastableMut>(node: &'a mut N) -> Option<Self>;
}



/// Means that this node can be traversed and all of its children found.
///
/// Lovingly also called the "babysitter" trait.
///
/// This trait allows read-only, by-reference access to the children. See [`VisitMut`] for mutable,
/// by-reference access or [`VisitOwned`] for consuming, owned access.
///
/// # Generics
/// - `R`: Some [`Default`] and [`Composable`] type that is used to carry results of the visiting
///   process. A value of `()` means nothing is returned.
pub trait Visit: Downcastable {
    /// Visits the node "standardly", i.e., traverses its children without visiting the node
    /// itself.
    ///
    /// This function should be implemented to call [`Visitor::visit()`] on each of its direct
    /// children. This makes every node responsible for traversing itself "by default".
    ///
    /// # Arguments
    /// - `visitor`: A [`Visitor`] that is programmed with traversal-specific visits for some
    ///   nodes. If it hasn't got one for the node you give it, it will instead defer to that
    ///   node's [`Visit`] implementation.
    ///
    /// # Returns
    fn visit<V: Visitor>(&self, visitor: &mut V) -> V::Result;
}

// Std impls
impl Visit for ! {
    #[inline(always)]
    fn visit<V: Visitor>(&self, _visitor: &mut V) -> V::Result {
        #[cfg(debug_assertions)]
        panic!("It is unsound to call Visit::visit() on `!`!");
        #[cfg(not(debug_assertions))]
        // SAFETY: `!` can never be constructed and hence, this method can never be called.
        // If someone goes out of their way (a lot!) to violate this constraint, then it's on them.
        // (But because we're friendly we'll be panicking in the debug profile).
        unsafe {
            std::hint::unreachable_unchecked()
        }
    }
}
impl Visit for () {
    #[inline(always)]
    fn visit<V: Visitor>(&self, _visitor: &mut V) -> V::Result { Initializable::init() }
}

// Pointer-like impls
visit_ptr_impl!(Box<T>);
visit_ptr_impl!(Rc<T>);
visit_ptr_impl!(Arc<T>);



/// Means that this node can be traversed and all of its children found.
///
/// This trait allows mutable, by-reference access to the children. See [`Visit`] for read-only,
/// by-reference access or [`VisitOwned`] for consuming, owned access.
///
/// # Generics
/// - `R`: Some [`Default`] and [`Composable`] type that is used to carry results of the visiting
///   process. A value of `()` means nothing is returned.
pub trait VisitMut: DowncastableMut + Visit {
    /// Visits the node "standardly", i.e., traverses its children without visiting the node
    /// itself.
    ///
    /// This function should be implemented to call [`Visitor::visit()`] on each of its direct
    /// children. This makes every node responsible for traversing itself "by default".
    ///
    /// # Arguments
    /// - `visitor`: A [`Visitor`] that is programmed with traversal-specific visits for some
    ///   nodes. If it hasn't got one for the node you give it, it will instead defer to that
    ///   node's [`Visit`] implementation.
    ///
    /// # Returns
    fn visit_mut<V: VisitorMut>(&mut self, visitor: &mut V) -> V::Result;
}

// Std impls
impl VisitMut for ! {
    #[inline(always)]
    fn visit_mut<V: VisitorMut>(&mut self, _visitor: &mut V) -> V::Result {
        #[cfg(debug_assertions)]
        panic!("It is unsound to call VisitMut::visit_mut() on `!`!");
        #[cfg(not(debug_assertions))]
        // SAFETY: `!` can never be constructed and hence, this method can never be called.
        // If someone goes out of their way (a lot!) to violate this constraint, then it's on them.
        // (But because we're friendly we'll be panicking in the debug profile).
        unsafe {
            std::hint::unreachable_unchecked()
        }
    }
}
impl VisitMut for () {
    #[inline(always)]
    fn visit_mut<V: VisitorMut>(&mut self, _visitor: &mut V) -> V::Result { Initializable::init() }
}

// Pointer-like impls
impl<T: VisitMut> VisitMut for Box<T> {
    #[inline(always)]
    fn visit_mut<V: VisitorMut>(&mut self, visitor: &mut V) -> V::Result {
        // NOTE: Don't forget to alternate, or the visitor won't get the chance to catch the
        // nested value!
        visitor.visit_mut::<T>(self)
    }
}



/// A trait for implementing something that has custom visit functions for a [`Node`].
pub trait Visitor {
    /// A type returned by traversal functions of this visitor.
    ///
    /// [`Composable`] (and hence [`Default`]) means that you can join two answers of two visiting
    /// functions and still get a meaningful result. For example, sum two counts.
    type Result: Composable;

    /// Visits the given node, using the custom implementation if available or else defaulting to
    /// the node's [`Visit`] implementation.
    ///
    /// # Arguments
    /// - `node`: The [`Visit`]able [`Node`] to visit.
    ///
    /// # Returns
    fn visit<N: Visit>(&mut self, node: &N) -> Self::Result;
}



/// A trait for implementing something that has custom visit functions for a [`Node`].
pub trait VisitorMut {
    /// A type returned by traversal functions of this visitor.
    ///
    /// [`Composable`] (and hence [`Default`]) means that you can join two answers of two visiting
    /// functions and still get a meaningful result. For example, sum two counts.
    type Result: Composable;

    /// Visits the given node, using the custom implementation if available or else defaulting to
    /// the node's [`VisitMut`] implementation.
    ///
    /// # Arguments
    /// - `node`: The [`VisitMut`]able [`Node`] to visit.
    ///
    /// # Returns
    fn visit_mut<N: VisitMut>(&mut self, node: &mut N) -> Self::Result;
}

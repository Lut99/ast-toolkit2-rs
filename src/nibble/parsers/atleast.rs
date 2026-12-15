//  AT LEAST.rs
//    by Lut99
//
//  Description:
//!   Module contributing [`AtLeast`] and associated auxillary types.
//!   
//!   Also see [`Collection`] to make your own collections compatible with this
//!   combinator.
//

use std::cell::{Ref, RefMut};
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, LinkedList, VecDeque};
use std::error::Error;
use std::fmt::{Display, Formatter, Result as FResult};
use std::ops::{Deref, DerefMut};
use std::rc::Rc;
use std::sync::{Arc, MutexGuard, RwLockReadGuard, RwLockWriteGuard};

use super::super::error::{NibbleError, ResultExt as _};
use super::super::{Parsable, Slice};
use crate::diag::{Annotation, Diag, Diagnostic, Severity, Theme};
use crate::loc::{Loc, Located};


/***** HELPER MACROS *****/
macro_rules! collection_impl {
    ($name:ident<T>) => {
        impl<T> Collection for $name<T> {
            #[inline(always)]
            fn len(&self) -> usize { <$name<T>>::len(self) }
        }
    };
    ($name:ident<K, V>) => {
        impl<K, V> Collection for $name<K, V> {
            #[inline(always)]
            fn len(&self) -> usize { <$name<K, V>>::len(self) }
        }
    };
}

macro_rules! collection_ptr_impl {
    (__impl) => {
        #[inline(always)]
        fn len(&self) -> usize { <T as Collection>::len(self) }
    };

    ('a, $ty:ty) => {
        impl<'a, T: Collection> Collection for $ty {
            collection_ptr_impl!(__impl);
        }
    };
    ($ty:ty) => {
        impl<T: Collection> Collection for $ty {
            collection_ptr_impl!(__impl);
        }
    };
}





/***** AUXILLARY *****/
/// Defines a formatter for the [`AtLeast`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AtLeastFormatter<const COUNT: usize, F>(pub F);
impl<const COUNT: usize, F: Display> Display for AtLeastFormatter<COUNT, F> {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> FResult {
        Display::fmt(&self.0, f)?;
        if COUNT == 1 { write!(f, " with at least 1 element") } else { write!(f, " with at least {COUNT} element(s)") }
    }
}



/// Defines an error type for the [`AtLeast`].
#[derive(Debug, Eq, PartialEq)]
pub enum AtLeastError<const COUNT: usize, E> {
    AtLeast(usize, Loc),
    Error(E),
}
impl<const COUNT: usize, E: Display> Display for AtLeastError<COUNT, E> {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> FResult {
        match self {
            Self::AtLeast(_, _) => {
                if COUNT == 1 {
                    write!(f, "Expected at least 1 element")
                } else {
                    write!(f, "Expected at least {COUNT} elements")
                }
            },
            Self::Error(err) => Display::fmt(err, f),
        }
    }
}
impl<const COUNT: usize, E: Error> Error for AtLeastError<COUNT, E> {
    #[inline]
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::AtLeast(_, _) => None,
            Self::Error(err) => err.source(),
        }
    }
}
impl<const COUNT: usize, E: Diagnostic<EL> + Display, EL> Diagnostic<EL> for AtLeastError<COUNT, E> {
    #[inline]
    fn as_diag(&self) -> Diag<EL> {
        match self {
            Self::AtLeast(got, loc) => Diag {
                theme:  Theme::PLAIN,
                sev:    Severity::Error,
                code:   None,
                msg:    self.to_string(),
                notes:  Vec::new(),
                annots: vec![Annotation::error(loc).with_msg(format!("Got {got} element{}", if *got == 1 { "" } else { "s" }))],
            },
            Self::Error(err) => err.as_diag(),
        }
    }
}
impl<const COUNT: usize, E: Located> Located for AtLeastError<COUNT, E> {
    #[inline]
    fn loc(&self) -> Loc {
        match self {
            Self::AtLeast(_, loc) => *loc,
            Self::Error(err) => err.loc(),
        }
    }
}




/***** INTERFACES *****/
/// Interfaces with collections to see how many elements they have.
pub trait Collection {
    /// Returns the number of elements in this collection.
    fn len(&self) -> usize;
}

// Ptr-like impls
collection_ptr_impl!('a, &'a T);
collection_ptr_impl!('a, &'a mut T);
collection_ptr_impl!(Box<T>);
collection_ptr_impl!(Rc<T>);
collection_ptr_impl!(Arc<T>);
collection_ptr_impl!('a, Ref<'a, T>);
collection_ptr_impl!('a, RefMut<'a, T>);
collection_ptr_impl!('a, MutexGuard<'a, T>);
collection_ptr_impl!('a, RwLockReadGuard<'a, T>);
collection_ptr_impl!('a, RwLockWriteGuard<'a, T>);

// Std impls
impl<T> Collection for [T] {
    #[inline(always)]
    fn len(&self) -> usize { <[T]>::len(self) }
}
impl<const LEN: usize, T> Collection for [T; LEN] {
    #[inline(always)]
    fn len(&self) -> usize { <[T]>::len(self) }
}
collection_impl!(BinaryHeap<T>);
collection_impl!(BTreeSet<T>);
collection_impl!(HashSet<T>);
collection_impl!(LinkedList<T>);
collection_impl!(Vec<T>);
collection_impl!(VecDeque<T>);
collection_impl!(BTreeMap<K, V>);
collection_impl!(HashMap<K, V>);





/***** LIBRARY *****/
/// Combinator that wraps a `T`ype to force it have at least `COUNT` members.
///
/// [`Collection`] determines the interface with `T` to determine how many members where parsed.
pub struct AtLeast<const COUNT: usize, T>(pub T);

// Nibble
impl<const COUNT: usize, T: Collection + Parsable<E>, E> Parsable<E> for AtLeast<COUNT, T> {
    type Formatter = AtLeastFormatter<COUNT, T::Formatter>;
    type Error = AtLeastError<COUNT, T::Error>;

    #[inline(always)]
    fn expects() -> Self::Formatter { AtLeastFormatter(T::expects()) }

    #[inline]
    fn parse(input: Slice<E>) -> Result<(Self, Slice<E>), NibbleError<Self::Formatter, Self::Error>> {
        // Parse `T` normally first
        let (inner, rem) = T::parse(input).map_fmt(|_| Self::expects()).map_nerr(AtLeastError::Error)?;

        // Ensure at least `COUNT` elements are there
        if inner.len() >= COUNT { Ok((Self(inner), rem)) } else { Err(NibbleError::Error(AtLeastError::AtLeast(inner.len(), rem.error_loc()))) }
    }
}

// Compat
impl<const COUNT: usize, T> Deref for AtLeast<COUNT, T> {
    type Target = T;
    #[inline(always)]
    fn deref(&self) -> &Self::Target { &self.0 }
}
impl<const COUNT: usize, T> DerefMut for AtLeast<COUNT, T> {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.0 }
}
impl<const COUNT: usize, T> From<T> for AtLeast<COUNT, T> {
    #[inline(always)]
    fn from(value: T) -> Self { Self(value) }
}

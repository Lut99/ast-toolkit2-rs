//  NONEMPTY.rs
//    by Lut99
//
//  Description:
//!   Provides [`NonEmpty`].
//

// Modules
#[cfg(feature = "loc")]
mod loc;
#[cfg(feature = "nibble")]
pub mod nibble;
#[cfg(feature = "serde")]
mod serde;
#[cfg(feature = "tree")]
mod tree;
#[cfg(feature = "visit")]
mod visit;

// Imports & Exports
use std::fmt::{Debug, Formatter, Result as FResult};
use std::ops::{Bound, Index, IndexMut, RangeBounds};
use std::slice::SliceIndex;

#[cfg(feature = "decl-macros")]
pub use ast_toolkit2_decl_macros::nonempty;


/***** TYPE ALIASES *****/
/// Iterator for visiting each element read-only.
pub type Iter<'a, T> = std::slice::Iter<'a, T>;
/// Iterator for visiting each element mutably.
pub type IterMut<'a, T> = std::slice::IterMut<'a, T>;
/// Iterator for visiting each element by ownership.
pub type IntoIter<T> = std::vec::IntoIter<T>;
/// Iterator returned by [`NonEmpty::drain()`].
pub type Drain<'a, T> = std::vec::Drain<'a, T>;





/***** LIBRARY *****/
/// A [`Vec`]-like type that forces there to always be at least one element.
#[derive(Clone, Eq, Ord, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(::serde::Serialize))]
pub struct NonEmpty<T>(Vec<T>);

// Constructors
impl<T> NonEmpty<T> {
    /// Constructor for the NonEmpty that takes its first element.
    ///
    /// # Arguments
    /// - `first`: The first element to insert in the NonEmpty.
    ///
    /// # Returns
    /// A new NonEmpty with only `first` in it.
    #[inline(always)]
    pub fn new(first: T) -> Self { Self(vec![first]) }

    /// Constructor for the NonEmpty that takes its first element, and immediately allocates space
    /// for more elements.
    ///
    /// # Arguments
    /// - `additional`: The amount of elements to reserve space for _in addition to_ first. Note
    ///   the actually resulting capacity may be larger than `1 + additional` if this is deemed so
    ///   by the allocator. See [`Vec::with_capacity()`] for more information.
    /// - `first`: The first element to insert in the NonEmpty.
    ///
    /// # Returns
    /// A new NonEmpty with only `first` in it, and it can accept at least `additional` more
    /// elements before re-allocating.
    #[inline(always)]
    pub fn with_capacity(additional: usize, first: T) -> Self {
        let mut inner = Vec::with_capacity(1 + additional);
        inner.push(first);
        Self(inner)
    }
}

// Collection
impl<T> NonEmpty<T> {
    /// Pushes a given element to the NonEmpty.
    ///
    /// Note that this may triggers a re-allocation if [`NonEmpty::capacity()`] is precisely
    /// [`NonEmpty::len()`].
    ///
    /// # Arguments
    /// - `elem`: The new element to add.
    ///
    /// # Returns
    /// Self for chaining.
    #[inline]
    pub fn push(&mut self, elem: T) -> &mut Self {
        self.0.push(elem);
        self
    }

    /// Pushes multiple elements to the NonEmpty in one go.
    ///
    /// Note that this may triggers a re-allocation if more elements are added than there is
    /// capacity for (i.e., [`NonEmpty::len()`] - [`NonEmpty::capacity()`] < number of elements in
    /// `elems`).
    ///
    /// Note this type also implements [`Extend::extend()`], except that this one is provided to
    /// be able to conveniently chain additions.
    ///
    /// # Arguments
    /// - `elems`: An [iterator-like](IntoIterator) yielding the elements to add.
    ///
    /// # Returns
    /// Self for chaining.
    #[inline]
    pub fn extend(&mut self, elems: impl IntoIterator<Item = T>) -> &mut Self {
        self.0.extend(elems);
        self
    }



    /// Removes an element from the NonEmpty.
    ///
    /// This version moves all elements coming after the removed one, one element forward.
    ///
    /// Note that it's actually impossible to remove the _last_ element without consuming the
    /// object. This function will panic if that is the case.
    ///
    /// # Arguments
    /// - `index`: The zero-indexed position in the list of the element to remove.
    ///
    /// # Returns
    /// The removed element.
    ///
    /// # Panics
    /// This function panics if `index` is out-of-range for the NonEmpty, or if this would remove
    /// the last element.
    #[inline]
    #[track_caller]
    pub fn remove(&mut self, index: usize) -> T {
        if self.0.len() == 1 {
            panic!("Cannot remove last element from NonEmpty")
        }
        self.0.remove(index)
    }

    /// Removes an element from the NonEmpty.
    ///
    /// This version does not preserve order and moves the last element at the position of the
    /// removed element.
    ///
    /// Note that it's actually impossible to remove the _last_ element without consuming the
    /// object. This function will panic if that is the case.
    ///
    /// # Arguments
    /// - `index`: The zero-indexed position in the list of the element to remove.
    ///
    /// # Returns
    /// The removed element.
    ///
    /// # Panics
    /// This function panics if `index` is out-of-range for the NonEmpty, or if this would remove
    /// the last element.
    #[inline]
    #[track_caller]
    pub fn swap_remove(&mut self, index: usize) -> T {
        if self.0.len() == 1 {
            panic!("Cannot remove last element from NonEmpty")
        }
        self.0.swap_remove(index)
    }

    /// Removes the last element in this iterator and returns it.
    ///
    /// # Returns
    /// The removed element, or [`None`] if this would remove the _last_ element in the array. This
    /// means that there is still an element left!
    #[inline]
    pub fn pop(&mut self) -> Option<T> {
        if self.0.len() == 1 {
            return None;
        }
        // NOTE: Always returns `Some`
        self.0.pop()
    }

    /// Removes the last element in this iterator and returns it, consuming `self`.
    ///
    /// This means that you can actually pop the last element in the NonEmpty.
    ///
    /// # Returns
    /// The last/only element in the NonEmpty.
    #[inline]
    pub fn pop_last(mut self) -> T {
        // SAFETY: There is always at least one element in the NonEmpty. It is also OK to get the
        // last one because the user gave up `self`.
        unsafe { self.0.pop().unwrap_unchecked() }
    }

    /// Removes all elements in the given range from the NonEmpty and returns them as an iterator.
    ///
    /// # Arguments
    /// - `range`: Some kind of [range-like](RangeBounds) that dictates the range in `self` to
    ///   remove.
    ///
    /// # Returns
    /// A [`DoubleEndedIterator`] that yields all removed elements in the range.
    ///
    /// # Panics
    /// This function panics if the `range` consumed the _entire_ NonEmpty. At least one element
    /// must remain.
    ///
    /// In addition, this function may also panic if `range` is empty (specifically, if its start
    /// is later than its end) or if it points outside of the NonEmpty. See [`Vec::drain()`] for
    /// more information.
    ///
    /// # Leaking
    /// This function might leak some elements if the returned iterator is forgotten before it is
    /// consumed. See [`Vec::drain()`] for more information.
    #[inline]
    #[track_caller]
    pub fn drain(&mut self, range: impl Debug + RangeBounds<usize>) -> Drain<'_, T> {
        // Check the range bounds
        let leaves_one_element: bool = match (range.start_bound(), range.end_bound()) {
            // Draining cases
            (Bound::Included(0) | Bound::Unbounded, Bound::Included(end)) if *end == self.0.len() - 1 => false,
            (Bound::Included(0) | Bound::Unbounded, Bound::Excluded(end)) if *end == self.0.len() => false,
            (Bound::Included(0) | Bound::Unbounded, Bound::Unbounded) => false,

            // Anything else is fine
            _ => true,
        };
        if !leaves_one_element {
            panic!("The range {range:?} does not leave a last element in this NonEmpty");
        }

        // Return the function
        self.0.drain(range)
    }
}
impl<T> Extend<T> for NonEmpty<T> {
    #[inline(always)]
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) { Self::extend(self, iter); }
}

// Capacity
impl<T> NonEmpty<T> {
    /// Ensures that, after calling, this NonEmpty can accomodate at least `additional` elements
    /// before it needs to re-allocate again.
    ///
    /// Does nothing if it already has capacity for the requested amount of elements.
    ///
    /// # Arguments
    /// - `additional`: The additional number of elements this NonEmpty should have capacity for
    ///   after this function returns. Note that, due to optimizations, the NonEmpty may have space
    ///   for _more_. See [`Vec::reserve()`] for more details.
    ///
    /// # Returns
    /// Self for chaining.
    #[inline(always)]
    #[track_caller]
    pub fn reserve(&mut self, additional: usize) -> &mut Self {
        self.0.reserve(additional);
        self
    }

    /// Returns the number of elements that this NonEmpty can accomodate _in total_.
    ///
    /// To find out how many you can add before this NonEmpty reallocates, subtract
    /// [`NonEmpty::len()`] from the result of this function.
    ///
    /// # Returns
    /// The total number of elements that can be stored in this NonEmpty before it has to
    /// re-allocate.
    #[inline(always)]
    pub const fn capacity(&self) -> usize { self.0.capacity() }
}

// Access
impl<T> NonEmpty<T> {
    /// Provides read-only access to the first element in the NonEmpty.
    ///
    /// This function always returns, as there is always at least one element.
    ///
    /// # Returns
    /// The first element.
    #[inline]
    pub const fn first(&self) -> &T {
        // SAFETY: The NonEmpty ensures that there is always at least one element, and
        // therefore, there is always a first one.
        unsafe { self.0.as_slice().first().unwrap_unchecked() }
    }

    /// Provides mutable access to the first element in the NonEmpty.
    ///
    /// This function always returns, as there is always at least one element.
    ///
    /// # Returns
    /// The first element.
    #[inline]
    pub const fn first_mut(&mut self) -> &mut T {
        // SAFETY: The NonEmpty ensures that there is always at least one element, and
        // therefore, there is always a first one.
        unsafe { self.0.as_mut_slice().first_mut().unwrap_unchecked() }
    }



    /// Provides read-only access to the element(s) at the given position.
    ///
    /// # Arguments
    /// - `index`: The zero-indexed position(s) of the element(s) to get access to.
    ///
    /// # Returns
    /// The element or [`None`] if `index` was out-of-bounds.
    #[inline(always)]
    pub fn get<I: SliceIndex<[T]>>(&self, index: I) -> Option<&I::Output> { self.0.get(index) }

    /// Provides read-only access to the element(s) at the given position.
    ///
    /// # Safety
    /// `index` must be within range of the NonEmpty.
    ///
    /// Note that an index of `0` is **always** within range, since there is always at least one
    /// element. See [`NonEmpty::first()`] for a function that does this unsafely for you.
    ///
    /// # Arguments
    /// - `index`: The zero-indexed position(s) of the element(s) to get access to.
    ///
    /// # Returns
    /// The element.
    #[inline(always)]
    pub unsafe fn get_unchecked<I: SliceIndex<[T]>>(&self, index: I) -> &I::Output { unsafe { self.0.get_unchecked(index) } }

    /// Provides mutable access to the element(s) at the given position.
    ///
    /// # Arguments
    /// - `index`: The zero-indexed position(s) of the element(s) to get access to.
    ///
    /// # Returns
    /// The element or [`None`] if `index` was out-of-bounds.
    #[inline(always)]
    pub fn get_mut<I: SliceIndex<[T]>>(&mut self, index: I) -> Option<&mut I::Output> { self.0.get_mut(index) }

    /// Provides mutable access to the element(s) at the given position.
    ///
    /// # Safety
    /// `index` must be within range of the NonEmpty.
    ///
    /// Note that an index of `0` is **always** within range, since there is always at least one
    /// element. See [`NonEmpty::first_mut()`] for a function that does this unsafely for you.
    ///
    /// # Arguments
    /// - `index`: The zero-indexed position(s) of the element(s) to get access to.
    ///
    /// # Returns
    /// The element.
    #[inline(always)]
    pub unsafe fn get_unchecked_mut<I: SliceIndex<[T]>>(&mut self, index: I) -> &mut I::Output { unsafe { self.0.get_unchecked_mut(index) } }



    /// Provides read-only access to the last element in the NonEmpty.
    ///
    /// This function always returns, as there is always at least one element.
    ///
    /// # Returns
    /// The last element.
    #[inline]
    pub const fn last(&self) -> &T {
        // SAFETY: The NonEmpty ensures that there is always at least one element, and
        // therefore, there is always a last one.
        unsafe { self.0.as_slice().last().unwrap_unchecked() }
    }

    /// Provides mutable access to the last element in the NonEmpty.
    ///
    /// This function always returns, as there is always at least one element.
    ///
    /// # Returns
    /// The last element.
    #[inline]
    pub const fn last_mut(&mut self) -> &mut T {
        // SAFETY: The NonEmpty ensures that there is always at least one element, and
        // therefore, there is always a last one.
        unsafe { self.0.as_mut_slice().last_mut().unwrap_unchecked() }
    }



    /// Provides access to the internals of the NonEmpty as a read-only slice.
    #[inline(always)]
    pub const fn as_slice(&self) -> &[T] { self.0.as_slice() }

    /// Provides access to the internals of the NonEmpty as a mutable slice.
    #[inline(always)]
    pub const fn as_mut_slice(&mut self) -> &mut [T] { self.0.as_mut_slice() }
}

// Props
impl<T> NonEmpty<T> {
    /// Returns the number of elements currently stored in the NonEmpty.
    #[inline(always)]
    pub const fn len(&self) -> usize { self.0.len() }

    /// Returns whether this list contains anything.
    ///
    /// # Returns
    /// False, always, since this cannot be empty.
    #[inline(always)]
    pub const fn is_empty(&self) -> bool { false }
}

// Ops
impl<T: Debug> Debug for NonEmpty<T> {
    #[inline(always)]
    fn fmt(&self, f: &mut Formatter<'_>) -> FResult {
        // Simply pretend this is a vector
        Debug::fmt(&self.0, f)
    }
}
impl<I: SliceIndex<[T]>, T> Index<I> for NonEmpty<T> {
    type Output = I::Output;
    #[inline(always)]
    fn index(&self, index: I) -> &Self::Output { &self.0[index] }
}
impl<I: SliceIndex<[T]>, T> IndexMut<I> for NonEmpty<T> {
    #[inline(always)]
    fn index_mut(&mut self, index: I) -> &mut Self::Output { &mut self.0[index] }
}

// Iters
impl<T> NonEmpty<T> {
    /// Returns an iterator yielding all elements in the NonEmpty by read-only reference.
    #[inline(always)]
    pub fn iter(&self) -> <&Self as IntoIterator>::IntoIter { self.into_iter() }

    /// Returns an iterator yielding all elements in the NonEmpty by mutable reference.
    #[inline(always)]
    pub fn iter_mut(&mut self) -> <&mut Self as IntoIterator>::IntoIter { self.into_iter() }
}
impl<'a, T> IntoIterator for &'a NonEmpty<T> {
    type Item = &'a T;
    type IntoIter = Iter<'a, T>;

    #[inline(always)]
    fn into_iter(self) -> Self::IntoIter { self.0.iter() }
}
impl<'a, T> IntoIterator for &'a mut NonEmpty<T> {
    type Item = &'a mut T;
    type IntoIter = IterMut<'a, T>;

    #[inline(always)]
    fn into_iter(self) -> Self::IntoIter { self.0.iter_mut() }
}
impl<T> IntoIterator for NonEmpty<T> {
    type Item = T;
    type IntoIter = IntoIter<T>;

    #[inline(always)]
    fn into_iter(self) -> Self::IntoIter { self.0.into_iter() }
}

// Conversion
impl<T> AsRef<[T]> for NonEmpty<T> {
    #[inline(always)]
    fn as_ref(&self) -> &[T] { self.0.as_slice() }
}
impl<T> AsMut<[T]> for NonEmpty<T> {
    #[inline(always)]
    fn as_mut(&mut self) -> &mut [T] { self.0.as_mut_slice() }
}
impl<T> FromIterator<T> for NonEmpty<T> {
    /// NOTE: `iter` must always yield at least one element, or this will panic!
    #[track_caller]
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut iter = iter.into_iter();
        let first = iter.next().unwrap_or_else(|| panic!("Cannot collect an empty iterator into a NonEmpty"));
        // NOTE: `with_capacity()` asks for capacity _excluding_ the first, so take the `size_hint`
        // only after the first element
        let size_hint = iter.size_hint();
        let mut res = Self::with_capacity(size_hint.1.unwrap_or(size_hint.0), first);
        res.extend(iter);
        res
    }
}

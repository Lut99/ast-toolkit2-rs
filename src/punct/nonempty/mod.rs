//  PUNCTUATED - NON EMPTY.rs
//    by Lut99
//
//  Description:
//!   Defines a data structure that stores two types alternating in a single
//!   sequence that is never empty.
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
use std::fmt::Debug;
use std::ops::{Bound, Index, IndexMut, RangeBounds};

#[cfg(feature = "serde")]
use ::serde::Serialize;
#[cfg(feature = "decl-macros")]
pub use ast_toolkit2_decl_macros::punct_ne;

use super::punctuated::Punctuated;
use super::{PunctIndex, PushPunctResult, ValueIndex};


/***** TYPE ALIASES *****/
/// Iterator for visiting each element read-only.
pub type Iter<'a, V, P> = super::punctuated::Iter<'a, V, P>;
/// Iterator for visiting each element mutably.
pub type IterMut<'a, V, P> = super::punctuated::IterMut<'a, V, P>;
/// Iterator for visiting each element by ownership.
pub type IntoIter<V, P> = super::punctuated::IntoIter<V, P>;

/// Iterator for visiting only the values read-only.
pub type Values<'a, V, P> = super::punctuated::Values<'a, V, P>;
/// Iterator for visiting only the values mutably.
pub type ValuesMut<'a, V, P> = super::punctuated::ValuesMut<'a, V, P>;
/// Iterator for visiting only the values by ownership.
pub type IntoValues<V, P> = super::punctuated::IntoValues<V, P>;

/// Iterator for visiting only the punctuation read-only.
pub type Puncts<'a, V, P> = super::punctuated::Puncts<'a, V, P>;
/// Iterator for visiting only the punctuation mutably.
pub type PunctsMut<'a, V, P> = super::punctuated::PunctsMut<'a, V, P>;
/// Iterator for visiting only the punctuation by ownership.
pub type IntoPuncts<V, P> = super::punctuated::IntoPuncts<V, P>;

/// Iterator returned by [`PunctuatedNonEmpty::drain()`].
pub type Drain<V, P> = super::punctuated::Drain<V, P>;





/***** LIBRARY *****/
/// A variation on a [`Punctuated`](super::Punctuated) that always has at least one value in it.
///
/// It makes no guarantees about qthe minimum number of punctuations.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(Serialize))]
pub struct PunctuatedNonEmpty<V, P>(Punctuated<V, P>);

// Constructors
impl<V, P> PunctuatedNonEmpty<V, P> {
    /// Constructor for PunctuatedNonEmpty that will initialize with only the given value.
    ///
    /// # Arguments
    /// - `first`: The first value to put in the PunctuatedNonEmpty.
    ///
    /// # Returns
    /// A new PunctuatedNonEmpty that only carries `first`.
    #[inline(always)]
    pub fn new(first: V) -> Self { Self(Punctuated::singleton(first)) }

    /// Constructor for PunctuatedNonEmpty that will initialize as empty, but with space for a certain
    /// number of values allocated.
    ///
    /// The list can, for the same capacity of values, store exactly that amount of punctuations.
    /// I.e., it has space for the right number of punctuation (including a trailing one).
    ///
    /// # Arguments
    /// - `additional`: The minimum number of values to allocate space for _in addition to_ the
    ///   `first` element.
    /// - `first`: The first value to put in the PunctuatedNonEmpty.
    ///
    /// # Returns
    /// A new PunctuatedNonEmpty that only carries `first`, but can insert at least `capacity`
    /// number of values & punctuations before it has to re-allocate.
    #[inline]
    pub fn with_capacity(additional: usize, first: V) -> Self {
        let mut inner = Punctuated::with_capacity(1 + additional);
        inner.push_value(first);
        Self(inner)
    }
}

// Pushing
impl<V, P: Default> PunctuatedNonEmpty<V, P> {
    /// Pushes a new value to the list.
    ///
    /// If there was no trailing punctuation at the end of it, then it will insert a new one using
    /// [`P::default()`](Default::default()).
    ///
    /// # Arguments
    /// - `value`: Some new `V`alue to push to the end of the list.
    ///
    /// # Returns
    /// Self for chaining.
    #[inline]
    pub fn push(&mut self, value: V) -> &mut Self {
        self.0.push(value);
        self
    }

    /// Extends the list with multiple new values.
    ///
    /// Missing punctuation, either at the end of the existing last value or in between given
    /// values, is inserted by using [`P::default()`](Default::default()).
    ///
    /// # Arguments
    /// - `values`: Something producing `V`alues to insert at the end of the list. Note that the
    ///   matching iterator's [`Iterator::size_hint()`] function is used to optimize the vector re-
    ///   allocation.
    ///
    /// # Returns
    /// Self for chaining.
    #[inline]
    pub fn extend(&mut self, values: impl IntoIterator<Item = V>) -> &mut Self {
        self.0.extend(values);
        self
    }
}
impl<V, P> PunctuatedNonEmpty<V, P> {
    /// Pushes a new value to the list.
    ///
    /// You must be sure to already have pushed a `P`unctuation if this is not the first element in
    /// the list. When in doubt, you can only push when [`PunctuatedNonEmpty::can_push_value()`]
    /// returns true.
    ///
    /// Alternatively, if your `P` implements [`Default`], refer to [`PunctuatedNonEmpty::push()`]
    /// to inject any missing punctuation automatically instead.
    ///
    /// # Arguments
    /// - `value`: Some new `V`alue to push to the end of the list.
    ///
    /// # Returns
    /// Self for chaining.
    ///
    /// # Panics
    /// This function will panic if this list is non-empty and has no trailing punctuation.
    #[inline]
    #[track_caller]
    pub fn push_value(&mut self, value: V) -> &mut Self {
        self.0.push_value(value);
        self
    }

    /// Pushes a new value to the list _without_ checking it was safe to do so, first.
    ///
    /// Use this function only when you're sure the requirement above is met. If you're not, use
    /// [`Punctuated::push_value()`] to have the implementation check it for you. Alternatively, if
    /// your `P` implements [`Default`], refer to [`PunctuatedNonEmpty::push()`] to inject any
    /// missing punctuation automatically instead.
    ///
    /// # Safety
    /// You must be sure to already have pushed a `P`unctuation. When in doubt, you can only push
    /// when [`PunctuatedNonEmpty::can_push_value()`] returns true.
    ///
    /// # Arguments
    /// - `value`: Some new `V`alue to push to the end of the list.
    ///
    /// # Returns
    /// Self for chaining.
    #[inline]
    #[track_caller]
    pub unsafe fn push_value_unchecked(&mut self, value: V) -> &mut Self {
        unsafe { self.0.push_value_unchecked(value) };
        self
    }

    /// Pushes a new punctuation to the list.
    ///
    /// This will add a trailing punctuation to the last value in the list. If there is no value,
    /// then this function will do nothing.
    ///
    /// If there already was a trailing punctuation, it will be overwritten.
    ///
    /// Because of this behaviour, this function does not affect the
    /// [capacity](PunctuatedNonEmpty::capacity()) of the list.
    ///
    /// # Arguments
    /// - `punct`: Some new `P`unctuation to push to the end of the list.
    ///
    /// # Returns
    /// The only `P`unctuation if there was any.
    #[inline]
    pub fn push_punct(&mut self, punct: P) -> Option<P> {
        match self.0.push_punct(punct) {
            PushPunctResult::Overwrite(prev) => Some(prev),
            PushPunctResult::Inserted | PushPunctResult::Skipped => None,
        }
    }



    /// Returns whether it is safe to call [`PunctuatedNonEmpty::push_value()`] or
    /// [`PunctuatedNonEmpty::push_value_unchecked()`].
    ///
    /// Specifically, it is safe to do so when the list is empty
    /// ([`PunctuatedNonEmpty::is_empty()`]) or otherwise has trailing punctuation
    /// ([`PunctuatedNonEmpty::has_trailing()`]).
    ///
    /// # Returns
    /// True if the list if ready to accept a new `V`alue, or false otherwise.
    #[inline(always)]
    pub const fn can_push_value(&self) -> bool { self.0.can_push_value() }
}

// Popping
impl<V: Debug, P: Debug> PunctuatedNonEmpty<V, P> {
    /// Pops the last value from the punctuated list.
    ///
    /// If this value had a trailing punctuation, it is popped also.
    ///
    /// # Returns
    /// A pair of the removed value and, if there was a trailing punctuation, that punctuation. If
    /// the list would be left empty by the pop, [`None`] is returned instead and the only value
    /// (with associated punctuated) are left in-place.
    #[inline]
    pub fn pop(&mut self) -> Option<(V, Option<P>)> {
        if self.0.len() == 1 {
            return None;
        }
        // NOTE: Always returns `Some`
        self.0.pop()
    }

    /// Pops the trailing punctuation off this list, if any.
    ///
    /// This will _not_ remove values if there is no trailing punctuation.
    ///
    /// Note that this function leaves the length of the list untouched.
    ///
    /// # Returns
    /// The popped `P`unctuation if there was any trailing.
    #[inline(always)]
    pub const fn pop_trailing_punct(&mut self) -> Option<P> { self.0.pop_trailing_punct() }

    /// Pops the last value from the punctuated list.
    ///
    /// If this value had a trailing punctuation, it is popped also.
    ///
    /// Since `self` is consumed, this actually allows you to pop the only value.
    ///
    /// # Returns
    /// A pair of the removed value and, if there was a trailing punctuation, that punctuation.
    #[inline]
    pub fn pop_last(mut self) -> (V, Option<P>) {
        // SAFETY: Since there is always at least one item, this is totally cool to do
        unsafe { self.0.pop().unwrap_unchecked() }
    }

    /// Removes a `(value, punctuation)`-pair from the punctuated list and returns them both.
    ///
    /// All elements coming after the given pair are moved forward.
    ///
    /// # Arguments
    /// - `index`: The position in the list of the pair to remove.
    ///
    /// # Returns
    /// A `(V, Option<P>)`-pair that is the removed pair.
    ///
    /// # Panics
    /// This function panics if `index` is out-of-bounds for the list or if this would remove the
    /// last element in a list.
    #[inline]
    #[track_caller]
    pub fn remove(&mut self, index: usize) -> (V, Option<P>) {
        if self.0.len() == 1 {
            panic!("Cannot remove last element in PunctuatedNonEmpty");
        }
        self.0.remove(index)
    }

    /// Removes a given range of values from the punctuated list.
    ///
    /// This operation is very similar to [`Punctuated::drain()`], except that it does not return
    /// the removed elements. Due to that function's relatively unoptimized implementation, using
    /// this one can achieve nice speed benifits if it's possible for you to use it.
    ///
    /// # Arguments
    /// - `range`: Some range of indices that determines the slice of values to remove from the
    ///   list.
    ///
    /// # Returns
    /// How many elements were actually removed from the range.
    #[inline]
    pub fn remove_range(&mut self, range: impl Debug + RangeBounds<usize>) {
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

        // Now let the inner function do the work
        self.0.remove_range(range)
    }

    /// Drains the given ranges of values from the punctuated list.
    ///
    /// # Optimization
    /// Note that, for safety reasons, this draining is less optimized than that of the standard
    /// library's [`Vec`](Vec::drain()). In particular, this function will ensure that the list is
    /// already updated _before_ the iterator is returned, meaning it does not depend on the
    /// original vector anymore.
    ///
    /// As such, if you're not interested in the results, consider using
    /// [`Punctuated::remove_range()`] instead.
    ///
    /// # Arguments
    /// - `range`: Some range of indices that determines the slice of values to remove from the
    ///   list.
    ///
    /// # Returns
    /// A [`DoubleEndedIterator`] yielding removed elements.
    #[inline]
    pub fn drain(&mut self, range: impl Debug + RangeBounds<usize>) -> Drain<V, P> {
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

        // Now let the inner function do the work
        self.0.drain(range)
    }
}

// Non-resizing element access
impl<V, P> PunctuatedNonEmpty<V, P> {
    /// Returns the first _value_ in the punctuated list.
    ///
    /// # Returns
    /// A reference to the first value in the list, which always exists because this list is
    /// non-empty.
    #[inline(always)]
    pub const fn first(&self) -> &V {
        // SAFETY: This is unwrappable because we make sure to always have at least one element in
        // `self`
        unsafe { self.0.first().unwrap_unchecked() }
    }

    /// Returns the first _value_ in the punctuated list, mutably.
    ///
    /// # Returns
    /// A mutable reference to the first value in the list, which always exists because this list
    /// is non-empty.
    #[inline(always)]
    pub const fn first_mut(&mut self) -> &mut V {
        // SAFETY: This is unwrappable because we make sure to always have at least one element in
        // `self`
        unsafe { self.0.first_mut().unwrap_unchecked() }
    }

    /// Returns the first value/punctuation pair in the punctuated list.
    ///
    /// # Returns
    /// A reference to the first value and, if any, its punctuation in the list.
    #[inline]
    pub const fn first_pair(&self) -> (&V, Option<&P>) {
        // SAFETY: This is unwrappable because we make sure to always have at least one element in
        // `self`
        unsafe { self.0.first_pair().unwrap_unchecked() }
    }

    /// Returns the first value/punctuation pair in the punctuated list, mutably.
    ///
    /// # Returns
    /// A mutable reference to the first value and, if any, its punctuation in the list.
    #[inline]
    pub fn first_pair_mut(&mut self) -> (&mut V, Option<&mut P>) {
        // SAFETY: This is unwrappable because we make sure to always have at least one element in
        // `self`
        unsafe { self.0.first_pair_mut().unwrap_unchecked() }
    }



    /// Returns the last _value_ in the punctuated list.
    ///
    /// # Returns
    /// A reference to the last value in the list, which always exists because this list is
    /// non-empty.
    #[inline(always)]
    pub const fn last(&self) -> &V {
        // SAFETY: This is unwrappable because we make sure to always have at least one element in
        // `self`
        unsafe { self.0.last().unwrap_unchecked() }
    }

    /// Returns the last _value_ in the punctuated list, mutably.
    ///
    /// # Returns
    /// A mutable reference to the last value in the list, which always exists because this list is
    /// non-empty.
    #[inline(always)]
    pub const fn last_mut(&mut self) -> &mut V {
        // SAFETY: This is unwrappable because we make sure to always have at least one element in
        // `self`
        unsafe { self.0.last_mut().unwrap_unchecked() }
    }

    /// Returns the last value/punctuation pair in the punctuated list.
    ///
    /// # Returns
    /// A reference to the last value and, if any, its punctuation in the list.
    #[inline]
    pub const fn last_pair(&self) -> (&V, Option<&P>) {
        // SAFETY: This is unwrappable because we make sure to always have at least one element in
        // `self`
        unsafe { self.0.last_pair().unwrap_unchecked() }
    }

    /// Returns the last value/punctuation pair in the punctuated list, mutably.
    ///
    /// # Returns
    /// A mutable reference to the last value and, if any, its punctuation in the list.
    #[inline]
    pub const fn last_pair_mut(&mut self) -> (&mut V, Option<&mut P>) {
        // SAFETY: This is unwrappable because we make sure to always have at least one element in
        // `self`
        unsafe { self.0.last_pair_mut().unwrap_unchecked() }
    }



    /// Returns the _value_ at the given index of the punctuated list.
    ///
    /// # Arguments
    /// - `index`: The index to get the element at.
    ///
    /// # Returns
    /// A reference to the value in the list at position `index`, or [`None`] if the `index` was
    /// out-of-bounds.
    #[inline(always)]
    pub const fn get(&self, index: usize) -> Option<&V> { self.0.get(index) }

    /// Returns the _value_ at the given index of the punctuated list, mutably.
    ///
    /// # Arguments
    /// - `index`: The index to get the element at.
    ///
    /// # Returns
    /// A mutable reference to the value in the list at position `index`, or [`None`] if the
    /// `index` was out-of-bounds.
    #[inline(always)]
    pub const fn get_mut(&mut self, index: usize) -> Option<&mut V> { self.0.get_mut(index) }



    /// Returns the _punctuation_ at the given index of the punctuated list.
    ///
    /// # Arguments
    /// - `index`: The index to get the punctuation at.
    ///
    /// # Returns
    /// A reference to the punctation in the list at position `index`, or [`None`] if the `index`
    /// was out-of-bounds. It may also return [`None`] if `index` pointed to the end of the list
    /// but there was no trailing punctuation.
    #[inline(always)]
    pub const fn get_punct(&self, index: usize) -> Option<&P> { self.0.get_punct(index) }

    /// Returns the _punctuation_ at the given index of the punctuated list, mutably.
    ///
    /// # Arguments
    /// - `index`: The index to get the punctuation at.
    ///
    /// # Returns
    /// A mutable reference to the punctation in the list at position `index`, or [`None`] if the
    /// `index` was out-of-bounds. It may also return [`None`] if `index` pointed to the end of the
    /// list but there was no trailing punctuation.
    #[inline(always)]
    pub const fn get_punct_mut(&mut self, index: usize) -> Option<&mut P> { self.0.get_punct_mut(index) }



    /// Returns a full pair of a value with its (optional) punctuation at the given index of the
    /// punctuated list.
    ///
    /// # Arguments
    /// - `index`: The index to get the value & punctuation at.
    ///
    /// # Returns
    /// A reference to a pair of value and its suffixing punctuation, if any, or [`None`] if
    /// `index` is out-of-bounds.
    ///
    /// The punctuation is only missing if `index` points to the last element, but there was no
    /// [trailing punctuation](Punctuated::has_trailing()).
    #[inline(always)]
    pub const fn get_pair(&self, index: usize) -> Option<(&V, Option<&P>)> { self.0.get_pair(index) }

    /// Returns a full pair of a value with its (optional) punctuation at the given index of the
    /// punctuated list, mutably.
    ///
    /// # Arguments
    /// - `index`: The index to get the value & punctuation at.
    ///
    /// # Returns
    /// A mutable reference to a pair of value and its suffixing punctuation, if any, or [`None`]
    /// if `index` is out-of-bounds.
    ///
    /// The punctuation is only missing if `index` points to the last element, but there was no
    /// [trailing punctuation](Punctuated::has_trailing()).
    #[inline(always)]
    pub const fn get_pair_mut(&mut self, index: usize) -> Option<(&mut V, Option<&mut P>)> { self.0.get_pair_mut(index) }
}

// Capacity
impl<V, P> PunctuatedNonEmpty<V, P> {
    /// Ensures there is space for at least a given number of additional values.
    ///
    /// This function has the same guarantees as [`Vec::reserve()`]. Specifically, it guarantees
    /// that no reallocation will happen if the [`Punctuated::capacity()`] is enough to cover the
    /// requested number of values.
    ///
    /// Note that, because values are paired with punctuations, pushing punctuations does not
    /// matter for the capacity; i.e., there is space for exactly the same number of punctuations
    /// as there is for values.
    ///
    /// # Arguments
    /// - `additional`: The number of _additional_ values to _at least_ reserve space for.
    #[inline(always)]
    pub fn reserve(&mut self, additional: usize) { self.0.reserve(additional) }

    /// Returns the number of values this list can store before having to re-allocate.
    ///
    /// Note that, unlike [`Punctuated::reserve()`], this is the _total_ capacity of the list. Not
    /// "what remains".
    ///
    /// For every value in the list, a punctuation can be stored for free, because they are matched
    /// to values.
    ///
    /// # Returns
    /// The number of values that can be stored in this list before reallocation.
    #[inline(always)]
    pub const fn capacity(&self) -> usize { self.0.capacity() }
}

// Properties
impl<V, P> PunctuatedNonEmpty<V, P> {
    /// Returns whether this list has a trailing punctuation.
    ///
    /// To have a trailing punctuation, there must be at least one element, and then
    /// [`Punctuated::push_punct()`] must have been called after anything pushing a value.
    ///
    /// # Returns
    /// True if there is a trailing punctuation stored in this list, or false otherwise.
    #[inline(always)]
    pub const fn has_trailing(&self) -> bool { self.0.has_trailing() }

    /// Returns the number of values in this list.
    ///
    /// You can deduce the number of punctuations from that. It is equal to the number of values,
    /// minus 1 but only [if there is _no_ trailing punctuation](Punctuated::has_trailing()). For
    /// your convenience, this is done automatically in [`Punctuated::punct_len()`].
    ///
    /// # Returns
    /// The number of values stored in this list.
    #[inline(always)]
    pub const fn len(&self) -> usize { self.0.len() }

    /// Returns the number of punctuation in this list.
    ///
    /// This is usually the same as the [number of values](Punctuated::len()), except that it may
    /// be one smaller [if a trailing punctuation is _not_ present](Punctuated::has_trailing()).
    ///
    /// # Returns
    /// The number of punctuations stored in this list.
    #[inline(always)]
    pub const fn punct_len(&self) -> usize { self.0.punct_len() }

    /// Returns whether this list contains anything.
    ///
    /// # Returns
    /// False, always, since this cannot be empty.
    #[inline(always)]
    pub const fn is_empty(&self) -> bool { false }
}

// Ops
impl<V, P> Index<usize> for PunctuatedNonEmpty<V, P> {
    type Output = V;

    #[inline]
    #[track_caller]
    fn index(&self, index: usize) -> &Self::Output { <Self as Index<ValueIndex>>::index(self, ValueIndex(index)) }
}
impl<V, P> IndexMut<usize> for PunctuatedNonEmpty<V, P> {
    #[inline]
    #[track_caller]
    fn index_mut(&mut self, index: usize) -> &mut Self::Output { <Self as IndexMut<ValueIndex>>::index_mut(self, ValueIndex(index)) }
}
impl<V, P> Index<ValueIndex> for PunctuatedNonEmpty<V, P> {
    type Output = V;

    #[inline]
    fn index(&self, ValueIndex(index): ValueIndex) -> &Self::Output {
        self.get(index).unwrap_or_else(|| panic!("Value index {index} is out-of-bounds for PunctuatedNonEmpty of length {}", self.len()))
    }
}
impl<V, P> IndexMut<ValueIndex> for PunctuatedNonEmpty<V, P> {
    #[inline]
    #[track_caller]
    fn index_mut(&mut self, ValueIndex(index): ValueIndex) -> &mut Self::Output {
        let self_len: usize = self.len();
        self.get_mut(index).unwrap_or_else(|| panic!("Value index {index} is out-of-bounds for PunctuatedNonEmpty of length {self_len}"))
    }
}
impl<V, P> Index<PunctIndex> for PunctuatedNonEmpty<V, P> {
    type Output = P;

    #[inline]
    fn index(&self, PunctIndex(index): PunctIndex) -> &Self::Output {
        self.get_punct(index).unwrap_or_else(|| panic!("Punctuation index {index} is out-of-bounds for PunctuatedNonEmpty of length {}", self.len()))
    }
}
impl<V, P> IndexMut<PunctIndex> for PunctuatedNonEmpty<V, P> {
    #[inline]
    fn index_mut(&mut self, PunctIndex(index): PunctIndex) -> &mut Self::Output {
        let self_len: usize = self.len();
        self.get_punct_mut(index).unwrap_or_else(|| panic!("Punctuation index {index} is out-of-bounds for PunctuatedNonEmpty of length {self_len}"))
    }
}

// Iteration
impl<V, P> PunctuatedNonEmpty<V, P> {
    /// Returns an iterator over references to pairs of values and punctuations.
    ///
    /// For all non-last elements yielded by it, it holds that `P` is always [`Some`]. Only for the
    /// last element, if [`PunctuatedNonEmpty::has_trailing()`] returns false, is it [`None`].
    ///
    /// # Returns
    /// An iterator yielding `(V, Option<P>)`-pairs.
    #[inline(always)]
    pub fn iter(&self) -> Iter<'_, V, P> { self.0.iter() }

    /// Returns an iterator over mutable references to pairs of values and punctuations.
    ///
    /// For all non-last elements yielded by it, it holds that `P` is always [`Some`]. Only for the
    /// last element, if [`Punctuated::has_trailing()`] returns false, is it [`None`].
    ///
    /// # Returns
    /// An iterator yielding mutable `(V, Option<P>)`-pairs.
    #[inline(always)]
    pub fn iter_mut(&mut self) -> IterMut<'_, V, P> { self.0.iter_mut() }



    /// Consumes this Punctuated into an iterator that yields its values by ownership.
    ///
    /// # Returns
    /// An iterator yielding `V` by ownership.
    #[inline(always)]
    pub fn into_values(self) -> IntoValues<V, P> { self.0.into_values() }

    /// Consumes this Punctuated into an iterator that yields its values by reference.
    ///
    /// # Returns
    /// An iterator yielding `V`.
    #[inline(always)]
    pub fn values(&self) -> Values<'_, V, P> { self.0.values() }

    /// Consumes this Punctuated into an iterator that yields its values mutably.
    ///
    /// # Returns
    /// An iterator yielding mutable `V`.
    #[inline(always)]
    pub fn values_mut(&mut self) -> ValuesMut<'_, V, P> { self.0.values_mut() }



    /// Consumes this Punctuated into an iterator that yields its punctuation by ownership.
    ///
    /// Note that it may yield one element less than the length of the punctuated list. This can
    /// only happen if there was a last element which did not have a trailing punctuation.
    ///
    /// # Returns
    /// An iterator yielding `P` by ownership.
    #[inline(always)]
    pub fn into_puncts(self) -> IntoPuncts<V, P> { self.0.into_puncts() }

    /// Consumes this Punctuated into an iterator that yields its punctuation by reference.
    ///
    /// Note that it may yield one element less than the length of the punctuated list. This can
    /// only happen if there was a last element which did not have a trailing punctuation.
    ///
    /// # Returns
    /// An iterator yielding `P`.
    #[inline(always)]
    pub fn puncts(&self) -> Puncts<'_, V, P> { self.0.puncts() }

    /// Consumes this Punctuated into an iterator that yields its punctuation mutably.
    ///
    /// Note that it may yield one element less than the length of the punctuated list. This can
    /// only happen if there was a last element which did not have a trailing punctuation.
    ///
    /// # Returns
    /// An iterator yielding mutable `P`.
    #[inline(always)]
    pub fn puncts_mut(&mut self) -> PunctsMut<'_, V, P> { self.0.puncts_mut() }
}
impl<V, P> IntoIterator for PunctuatedNonEmpty<V, P> {
    type Item = (V, Option<P>);
    type IntoIter = IntoIter<V, P>;

    #[inline(always)]
    fn into_iter(self) -> Self::IntoIter { self.0.into_iter() }
}
impl<'a, V, P> IntoIterator for &'a PunctuatedNonEmpty<V, P> {
    type Item = (&'a V, Option<&'a P>);
    type IntoIter = Iter<'a, V, P>;

    #[inline(always)]
    fn into_iter(self) -> Self::IntoIter { self.iter() }
}
impl<'a, V, P> IntoIterator for &'a mut PunctuatedNonEmpty<V, P> {
    type Item = (&'a mut V, Option<&'a mut P>);
    type IntoIter = IterMut<'a, V, P>;

    #[inline(always)]
    fn into_iter(self) -> Self::IntoIter { self.iter_mut() }
}

// Conversion
impl<V, P: Default, I: IntoIterator<Item = V>> From<I> for PunctuatedNonEmpty<V, P> {
    /// NOTE: Will panic if there are no elements in `value`.
    #[inline(always)]
    #[track_caller]
    fn from(value: I) -> Self { Self::from_iter(value) }
}
impl<V, P: Default> FromIterator<V> for PunctuatedNonEmpty<V, P> {
    /// NOTE: Will panic if there are no elements in `iter`.
    #[inline]
    #[track_caller]
    fn from_iter<T: IntoIterator<Item = V>>(iter: T) -> Self {
        // Get the first element
        let mut iter = iter.into_iter();
        let first = iter.next().unwrap_or_else(|| panic!("Cannot collect empty iterator into PunctuatedNonEmpty"));

        // Build self and add the rest
        let size_hint = iter.size_hint();
        let mut punct = PunctuatedNonEmpty::with_capacity(size_hint.1.unwrap_or(size_hint.0), first);
        punct.extend(iter);
        punct
    }
}
impl<V, P> FromIterator<(V, Option<P>)> for PunctuatedNonEmpty<V, P> {
    /// NOTE: Will panic if there are no elements in `iter`.
    #[track_caller]
    fn from_iter<T: IntoIterator<Item = (V, Option<P>)>>(iter: T) -> Self {
        // Conjure up the iterator
        let mut iter = iter.into_iter();
        let mut i: usize = 0;
        if let Some((v, mut p)) = iter.next() {
            // Build the punctuated
            let size_hint: (usize, Option<usize>) = iter.size_hint();
            let mut punct = PunctuatedNonEmpty::with_capacity(size_hint.1.unwrap_or(size_hint.0), v);
            for (v, newp) in iter {
                i += 1;

                // We know we need a p
                punct.push_punct(p.unwrap_or_else(|| panic!("Missing punctuation before non-last value at position {i}")));

                // Add the value and carry the punctuation
                // SAFETY: We just pushed a punctuation, meaning it's always safe to push the value
                unsafe { punct.push_value_unchecked(v) };
                p = newp;
            }
            // The last one may be optional
            if let Some(p) = p {
                punct.push_punct(p);
            }
            punct
        } else {
            panic!("Cannot collect empty iterator into PunctuatedNonEmpty");
        }
    }
}





/***** TESTS *****/
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remove() {
        let mut punct = PunctuatedNonEmpty::<&str, &str>::from_iter([("value0", Some("punct0")), ("value1", None)]);
        assert_eq!(punct.remove(0), ("value0", Some("punct0")));
        assert_eq!(punct, PunctuatedNonEmpty::from_iter([("value1", None)]));

        let mut punct = PunctuatedNonEmpty::<&str, &str>::from_iter([("value0", Some("punct0")), ("value1", None)]);
        assert_eq!(punct.remove(1), ("value1", None));
        assert_eq!(punct, PunctuatedNonEmpty::from_iter([("value0", Some("punct0"))]));

        let mut punct =
            PunctuatedNonEmpty::<&str, &str>::from_iter([("value0", Some("punct0")), ("value1", Some("punct1")), ("value2", Some("punct2"))]);
        assert_eq!(punct.remove(0), ("value0", Some("punct0")));
        assert_eq!(punct, PunctuatedNonEmpty::from_iter([("value1", Some("punct1")), ("value2", Some("punct2"))]));
        assert_eq!(punct.remove(0), ("value1", Some("punct1")));
        assert_eq!(punct, PunctuatedNonEmpty::from_iter([("value2", Some("punct2"))]));

        let mut punct =
            PunctuatedNonEmpty::<&str, &str>::from_iter([("value0", Some("punct0")), ("value1", Some("punct1")), ("value2", Some("punct2"))]);
        assert_eq!(punct.remove(1), ("value1", Some("punct1")));
        assert_eq!(punct, PunctuatedNonEmpty::from_iter([("value0", Some("punct0")), ("value2", Some("punct2"))]));
        assert_eq!(punct.remove(1), ("value2", Some("punct2")));
        assert_eq!(punct, PunctuatedNonEmpty::from_iter([("value0", Some("punct0"))]));

        let mut punct =
            PunctuatedNonEmpty::<&str, &str>::from_iter([("value0", Some("punct0")), ("value1", Some("punct1")), ("value2", Some("punct2"))]);
        assert_eq!(punct.remove(2), ("value2", Some("punct2")));
        assert_eq!(punct, PunctuatedNonEmpty::from_iter([("value0", Some("punct0")), ("value1", Some("punct1"))]));
        assert_eq!(punct.remove(0), ("value0", Some("punct0")));
        assert_eq!(punct, PunctuatedNonEmpty::from_iter([("value1", Some("punct1"))]));
    }

    #[test]
    fn remove_range() {
        let mut punct = PunctuatedNonEmpty::<&str, &str>::new("value0");
        punct.remove_range(1..1);
        assert_eq!(punct, PunctuatedNonEmpty::new("value0"));

        let mut punct = PunctuatedNonEmpty::<&str, &str>::from_iter([("value0", Some("punct0"))]);
        punct.remove_range(1..1);
        assert_eq!(punct, PunctuatedNonEmpty::from_iter([("value0", Some("punct0"))]));

        let mut punct = PunctuatedNonEmpty::<&str, &str>::from_iter([("value0", Some("punct0")), ("value1", None)]);
        punct.remove_range(1..2);
        assert_eq!(punct, PunctuatedNonEmpty::from_iter([("value0", Some("punct0"))]));

        let mut punct = PunctuatedNonEmpty::<&str, &str>::from_iter([("value0", Some("punct0")), ("value1", Some("punct1"))]);
        punct.remove_range(1..1);
        punct.remove_range(1..2);
        punct.remove_range(1..1);
        assert_eq!(punct, PunctuatedNonEmpty::from_iter([("value0", Some("punct0"))]));

        let mut punct = PunctuatedNonEmpty::<&str, &str>::from_iter([("value0", Some("punct0")), ("value1", Some("punct1")), ("value2", None)]);
        punct.remove_range(1..1);
        punct.remove_range(1..2);
        punct.remove_range(1..2);
        punct.remove_range(1..1);
        assert_eq!(punct, PunctuatedNonEmpty::from_iter([("value0", Some("punct0"))]));

        let mut punct = PunctuatedNonEmpty::<&str, &str>::from_iter([("value0", Some("punct0")), ("value1", Some("punct1")), ("value2", None)]);
        punct.remove_range(1..);
        assert_eq!(punct, PunctuatedNonEmpty::from_iter([("value0", Some("punct0"))]));

        let mut punct = PunctuatedNonEmpty::<&str, &str>::from_iter([("value0", Some("punct0")), ("value1", Some("punct1")), ("value2", None)]);
        punct.remove_range(0..1);
        assert_eq!(punct, PunctuatedNonEmpty::from_iter([("value1", Some("punct1")), ("value2", None)]));
    }

    #[test]
    fn drain() {
        let mut punct = PunctuatedNonEmpty::<&str, &str>::new("value0");
        assert_eq!(punct.drain(1..1).collect::<Vec<_>>(), Vec::new());
        assert_eq!(punct, PunctuatedNonEmpty::new("value0"));

        let mut punct = PunctuatedNonEmpty::<&str, &str>::from_iter([("value0", Some("punct0"))]);
        assert_eq!(punct.drain(1..1).collect::<Vec<_>>(), Vec::new());
        assert_eq!(punct, PunctuatedNonEmpty::from_iter([("value0", Some("punct0"))]));

        let mut punct = PunctuatedNonEmpty::<&str, &str>::from_iter([("value0", Some("punct0")), ("value1", None)]);
        assert_eq!(punct.drain(1..2).collect::<Vec<_>>(), vec![("value1", None)]);
        assert_eq!(punct, PunctuatedNonEmpty::from_iter([("value0", Some("punct0"))]));

        let mut punct = PunctuatedNonEmpty::<&str, &str>::from_iter([("value0", Some("punct0")), ("value1", Some("punct1"))]);
        assert_eq!(punct.drain(1..1).collect::<Vec<_>>(), Vec::new());
        assert_eq!(punct.drain(1..2).collect::<Vec<_>>(), vec![("value1", Some("punct1"))]);
        assert_eq!(punct.drain(1..1).collect::<Vec<_>>(), Vec::new());
        assert_eq!(punct, PunctuatedNonEmpty::from_iter([("value0", Some("punct0"))]));

        let mut punct = PunctuatedNonEmpty::<&str, &str>::from_iter([("value0", Some("punct0")), ("value1", Some("punct1")), ("value2", None)]);
        assert_eq!(punct.drain(1..1).collect::<Vec<_>>(), Vec::new());
        assert_eq!(punct.drain(1..2).collect::<Vec<_>>(), vec![("value1", Some("punct1"))]);
        assert_eq!(punct.drain(1..2).collect::<Vec<_>>(), vec![("value2", None)]);
        assert_eq!(punct.drain(1..1).collect::<Vec<_>>(), Vec::new());
        assert_eq!(punct, PunctuatedNonEmpty::from_iter([("value0", Some("punct0"))]));

        let mut punct = PunctuatedNonEmpty::<&str, &str>::from_iter([("value0", Some("punct0")), ("value1", Some("punct1")), ("value2", None)]);
        assert_eq!(punct.drain(1..).collect::<Vec<_>>(), vec![("value1", Some("punct1")), ("value2", None)]);
        assert_eq!(punct, PunctuatedNonEmpty::from_iter([("value0", Some("punct0"))]));

        let mut punct = PunctuatedNonEmpty::<&str, &str>::from_iter([("value0", Some("punct0")), ("value1", Some("punct1")), ("value2", None)]);
        assert_eq!(punct.drain(0..1).collect::<Vec<_>>(), vec![("value0", Some("punct0"))]);
        assert_eq!(punct, PunctuatedNonEmpty::from_iter([("value1", Some("punct1")), ("value2", None)]));
    }
}

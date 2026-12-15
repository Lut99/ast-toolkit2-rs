//  PUNCTUATED - NON EMPTY.rs
//    by Lut99
//
//  Description:
//!   Defines a data structure that stores two types alternating in a single
//!   sequence that is never empty.
//

use std::ops::RangeBounds;

use super::punctuated::resolve_range;
use super::{PunctIndex, ValueIndex};


/***** LIBRARY *****/
/// A variation on a [`Punctuated`](super::Punctuated) that always has at least one value in it.
///
/// It makes no guarantees about the minimum number of punctuations.
pub struct PunctuatedNonEmpty<V, P> {
    /// The first element.
    first: V,
    /// Any subsequent element(s), with their `P`unctuation.
    elems: Vec<(P, V)>,
    /// The last, trailing punctuation, if any.
    trail: Option<P>,
}

// Constructors
impl<V, P> PunctuatedNonEmpty<V, P> {
    /// Constructor for PunctuatedNonEmpty that will initialize with only the given value.
    ///
    /// # Arguments
    /// - `first`: The first value to put in the PunctuatedNonEmpty.
    ///
    /// # Returns
    /// A new PunctuatedNonEmpty that only carries `first`.
    #[inline]
    pub const fn new(first: V) -> Self { Self { first, elems: Vec::new(), trail: None } }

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
    pub fn with_capacity(additional: usize, first: V) -> Self { Self { first, elems: Vec::with_capacity(additional), trail: None } }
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
        // Get the punctuation if there was one ready
        let punct = self.trail.take().unwrap_or_default();
        self.elems.push((punct, value));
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
        // Get the first punctuation to insert
        let mut punct = self.trail.take();
        self.elems.extend(values.into_iter().map(|v| (punct.take().unwrap_or_default(), v)));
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
        // Take the pending punctuation (or die trying)
        let punct = self.trail.take().unwrap_or_else(|| panic!("Cannot push a value to a PunctuatedNonEmpty without trailing punctuation"));
        self.elems.push((punct, value));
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
        // SAFETY: The user is responsible for ensuring that there is a trailing punctuation!
        let punct = unsafe { self.trail.take().unwrap_unchecked() };
        self.elems.push((punct, value));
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
    #[inline(always)]
    pub fn push_punct(&mut self, punct: P) -> Option<P> {
        // Simply put it in the `trail`
        self.trail.replace(punct)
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
    #[inline]
    pub fn can_push_value(&self) -> bool { self.is_empty() || self.has_trailing() }
}

// Popping
impl<V, P> PunctuatedNonEmpty<V, P> {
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
        // Do a swapping trick, since the `punct` in `elems` actually belongs to the previous
        // element
        let (punct, value) = self.elems.pop()?;
        let punct = self.trail.replace(punct);
        Some((value, punct))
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
    pub fn pop_trailing_punct(&mut self) -> Option<P> { self.trail.take() }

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
        // Stop, don't do anything if this would remove the last element.
        if self.elems.is_empty() {
            panic!("Cannot remove last element from PunctuatedNonEmpty");
        }

        // Two cases: touch the first element or not?
        if index == 0 {
            // Hard to visualize what we're doing. Image numbers as value and letters as punct:
            // (index = 0)
            // 0 [a 1 b 2 c 3 ...]
            // =>
            // 0 [b 2 c 3 ...] / a 1
            // 1 [b 2 c 3 ...] / a 0 (0 a)

            // Remove the first element from the list, if any
            let (punct, mut value) = self.elems.remove(0);
            // The becomes the new first element
            std::mem::swap(&mut self.first, &mut value);
            // Return it and the punctuation
            (value, Some(punct))
        } else {
            // Hard to visualize what we're doing. Image numbers as value and letters as punct:
            // (index = 1)
            // 0 [a 1 b 2 c 3 ...]
            // =>
            // 0 [b 2 c 3 ...] / a 1
            // =>
            // 0 [a 2 c 3 ...] / b 1 (1 b)
            //
            // OR
            //
            // (index = 1)
            // 0 [a 1] b
            // =>
            // 0 [] b / a 1
            // 0 [] a / b 1 (1 b)

            // Remove the necessary value from the list
            let (mut punct, value) = self.elems.remove(index - 1);
            if index < self.elems.len() {
                // SAFETY: The next punctuation is in the list, replace it with the one we just
                // popped
                std::mem::swap(&mut unsafe { self.elems.get_unchecked_mut(index) }.0, &mut punct);
                (value, Some(punct))
            } else {
                // Any punctuation is at the end of the list
                (value, self.trail.replace(punct))
            }
        }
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
    pub fn remove_range(&mut self, range: impl RangeBounds<usize>) {
        // Resolve the range to bounds
        let (start, stop) = resolve_range(range, 1 + self.elems.len());

        todo!() // sorry im out of juice, I'll do this tomorrow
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
    pub fn drain(&mut self, range: impl RangeBounds<usize>) -> ! {
        todo!() // sorry im out of juice, I'll do this tomorrow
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
    pub const fn first(&self) -> &V { &self.first }

    /// Returns the first _value_ in the punctuated list, mutably.
    ///
    /// # Returns
    /// A mutable reference to the first value in the list, which always exists because this list
    /// is non-empty.
    #[inline(always)]
    pub const fn first_mut(&mut self) -> &mut V { &mut self.first }

    /// Returns the first value/punctuation pair in the punctuated list.
    ///
    /// # Returns
    /// A reference to the first value and, if any, its punctuation in the list.
    #[inline]
    pub const fn first_pair(&self) -> (&V, Option<&P>) {
        // NOTE: Doing this verbosely to be `const`
        let punct = match self.elems.as_slice().first() {
            Some((p, _)) => Some(p),
            None => self.trail.as_ref(),
        };
        (&self.first, punct)
    }

    /// Returns the first value/punctuation pair in the punctuated list, mutably.
    ///
    /// # Returns
    /// A mutable reference to the first value and, if any, its punctuation in the list.
    #[inline]
    pub fn first_pair_mut(&mut self) -> (&mut V, Option<&mut P>) {
        // NOTE: Doing this verbosely to be `const`
        let punct = match self.elems.as_mut_slice().first_mut() {
            Some((p, _)) => Some(p),
            None => self.trail.as_mut(),
        };
        (&mut self.first, punct)
    }



    /// Returns the last _value_ in the punctuated list.
    ///
    /// # Returns
    /// A reference to the last value in the list, which always exists because this list is
    /// non-empty.
    #[inline(always)]
    pub const fn last(&self) -> &V {
        // NOTE: Doing this verbosely to be `const`
        match self.elems.as_slice().last() {
            Some((_, v)) => v,
            None => &self.first,
        }
    }

    /// Returns the last _value_ in the punctuated list, mutably.
    ///
    /// # Returns
    /// A mutable reference to the last value in the list, which always exists because this list is
    /// non-empty.
    #[inline(always)]
    pub const fn last_mut(&mut self) -> &mut V {
        // NOTE: Doing this verbosely to be `const`
        match self.elems.as_mut_slice().last_mut() {
            Some((_, v)) => v,
            None => &mut self.first,
        }
    }

    /// Returns the last value/punctuation pair in the punctuated list.
    ///
    /// # Returns
    /// A reference to the last value and, if any, its punctuation in the list.
    #[inline]
    pub const fn last_pair(&self) -> (&V, Option<&P>) { (self.last(), self.trail.as_ref()) }

    /// Returns the last value/punctuation pair in the punctuated list, mutably.
    ///
    /// # Returns
    /// A mutable reference to the last value and, if any, its punctuation in the list.
    #[inline]
    pub const fn last_pair_mut(&mut self) -> (&mut V, Option<&mut P>) {
        // NOTE: Cannot re-use `self.last_mut()` due to borrowing
        match self.elems.as_mut_slice().last_mut() {
            Some((_, v)) => (v, self.trail.as_mut()),
            None => (&mut self.first, self.trail.as_mut()),
        }
    }



    /// Returns the _value_ at the given index of the punctuated list.
    ///
    /// # Arguments
    /// - `index`: The index to get the element at.
    ///
    /// # Returns
    /// A reference to the value in the list at position `index`, or [`None`] if the `index` was
    /// out-of-bounds.
    #[inline]
    pub const fn get(&self, index: usize) -> Option<&V> {
        if index == 0 {
            Some(&self.first)
        } else if index - 1 < self.elems.len() {
            Some(&self.elems.as_slice()[index - 1].1)
        } else {
            None
        }
    }

    /// Returns the _value_ at the given index of the punctuated list, mutably.
    ///
    /// # Arguments
    /// - `index`: The index to get the element at.
    ///
    /// # Returns
    /// A mutable reference to the value in the list at position `index`, or [`None`] if the
    /// `index` was out-of-bounds.
    #[inline]
    pub const fn get_mut(&mut self, index: usize) -> Option<&mut V> {
        if index == 0 {
            Some(&mut self.first)
        } else if index - 1 < self.elems.len() {
            Some(&mut self.elems.as_mut_slice()[index - 1].1)
        } else {
            None
        }
    }



    /// Returns the _punctuation_ at the given index of the punctuated list.
    ///
    /// # Arguments
    /// - `index`: The index to get the punctuation at.
    ///
    /// # Returns
    /// A reference to the punctation in the list at position `index`, or [`None`] if the `index`
    /// was out-of-bounds. It may also return [`None`] if `index` pointed to the end of the list
    /// but there was no trailing punctuation.
    #[inline]
    pub fn get_punct(&self, index: usize) -> Option<&P> {
        if index < self.elems.len() {
            Some(&self.elems.as_slice()[index].0)
        } else if index == self.elems.len() {
            self.trail.as_ref()
        } else {
            None
        }
    }

    /// Returns the _punctuation_ at the given index of the punctuated list, mutably.
    ///
    /// # Arguments
    /// - `index`: The index to get the punctuation at.
    ///
    /// # Returns
    /// A mutable reference to the punctation in the list at position `index`, or [`None`] if the
    /// `index` was out-of-bounds. It may also return [`None`] if `index` pointed to the end of the
    /// list but there was no trailing punctuation.
    #[inline]
    pub const fn get_punct_mut(&mut self, index: usize) -> Option<&mut P> {
        if index < self.elems.len() {
            Some(&mut self.elems.as_mut_slice()[index].0)
        } else if index == self.elems.len() {
            self.trail.as_mut()
        } else {
            None
        }
    }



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
    #[inline]
    pub const fn get_pair(&self, index: usize) -> Option<(&V, Option<&P>)> {
        // Combinatorially explode the two cases
        if index == 0 && index < self.elems.len() {
            Some((&self.first, Some(&self.elems.as_slice()[index].0)))
        } else if index == 0 && index == self.elems.len() {
            Some((&self.first, self.trail.as_ref()))
        } else if index > 0 && index < self.elems.len() {
            Some((&self.elems.as_slice()[index - 1].1, Some(&self.elems.as_slice()[index].0)))
        } else if index > 0 && index == self.elems.len() {
            Some((&self.elems.as_slice()[index - 1].1, self.trail.as_ref()))
        } else {
            None
        }
    }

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
    #[inline]
    pub fn get_pair_mut(&mut self, index: usize) -> Option<(&mut V, Option<&mut P>)> {
        // Combinatorially explode the two cases
        if index == 0 && index < self.elems.len() {
            Some((&mut self.first, Some(&mut self.elems.as_mut_slice()[index].0)))
        } else if index == 0 && index == self.elems.len() {
            Some((&mut self.first, self.trail.as_mut()))
        } else if index > 0 && index < self.elems.len() {
            let slice = self.elems.as_mut_slice();
            Some((&mut slice[index - 1].1, Some(&mut slice[index].0)))
        } else if index > 0 && index == self.elems.len() {
            Some((&mut self.elems.as_mut_slice()[index - 1].1, self.trail.as_mut()))
        } else {
            None
        }
    }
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
    #[inline]
    pub fn reserve(&mut self, additional: usize) { self.elems.reserve(additional) }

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
    #[inline]
    pub fn capacity(&self) -> usize { 1 + self.elems.capacity() }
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
    #[inline]
    pub const fn has_trailing(&self) -> bool { self.trail.is_some() }

    /// Returns the number of values in this list.
    ///
    /// You can deduce the number of punctuations from that. It is equal to the number of values,
    /// minus 1 but only [if there is _no_ trailing punctuation](Punctuated::has_trailing()). For
    /// your convenience, this is done automatically in [`Punctuated::punct_len()`].
    ///
    /// # Returns
    /// The number of values stored in this list.
    #[inline]
    pub const fn len(&self) -> usize { 1 + self.elems.len() }

    /// Returns the number of punctuation in this list.
    ///
    /// This is usually the same as the [number of values](Punctuated::len()), except that it may
    /// be one smaller [if a trailing punctuation is _not_ present](Punctuated::has_trailing()).
    ///
    /// # Returns
    /// The number of punctuations stored in this list.
    #[inline]
    pub const fn punct_len(&self) -> usize { self.elems.len() + if self.trail.is_some() { 1 } else { 0 } }

    /// Returns whether this list contains anything.
    ///
    /// # Returns
    /// False, always, since this cannot be empty.
    #[inline(always)]
    pub const fn is_empty(&self) -> bool { false }
}

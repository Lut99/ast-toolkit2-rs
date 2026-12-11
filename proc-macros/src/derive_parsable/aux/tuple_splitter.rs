//  TUPLE SPLITTER.rs
//    by Lut99
//
//  Description:
//!   Contributes code for splitting an arbitrary sequence over nested tuples
//!   of a certain size.
//

use std::iter::Peekable;

use proc_macro2::{Delimiter, Group, Punct, Spacing, TokenStream as TokenStream2};
use quote::ToTokens;



/***** CONSTANTS *****/
/// The maximum size of each tuple.
pub const MAX_TUPLE_SIZE: usize = 16;





/***** AUXILLARY *****/
/// Kind of delimiters.
#[derive(Clone, Copy)]
pub enum Delim {
    Rust(Delimiter),
    Chevrons,
}
impl Delim {
    fn to_tokens<T: ToTokens>(&self, inner: T, tokens: &mut TokenStream2) {
        match self {
            Self::Rust(delim) => Group::new(*delim, inner.into_token_stream()).to_tokens(tokens),
            Self::Chevrons => {
                tokens.extend([Punct::new('<', Spacing::Alone)]);
                inner.to_tokens(tokens);
                tokens.extend([Punct::new('>', Spacing::Alone)]);
            },
        }
    }
}





/***** LIBRARY *****/
/// A splitter of something iterable into nested tuples of a specific size.
///
/// Note that this splitter is one-shot due to the mutating nature of iterators.
pub struct TupleSplitter<'a, F, I: Iterator<Item = IT>, IT>(Delim, &'a F, Option<IT>, Peekable<I>);

// Constructors
impl<'a, F, I: Iterator<Item = IT>, IT> TupleSplitter<'a, F, I, IT> {
    /// Constructor for the TupleSplitter.
    ///
    /// # Arguments
    /// - `delim`: The delimiters to apply when generating the tuple.
    /// - `prefix`: Some [`FnMut`] closure that generates [`ToTokens`] which, in turn, generates
    ///   a prefix name for every tuple.
    /// - `iter`: Some [`IntoIterator`] yielding something [`ToTokens`] that generates each item
    ///   to put in the tuple.
    #[inline(always)]
    pub fn new(delim: Delim, prefix: &'a F, iter: impl IntoIterator<IntoIter = I>) -> Self { Self(delim, prefix, None, iter.into_iter().peekable()) }

    /// Constructor for the TupleSplitter that uses parenthesis.
    ///
    /// # Arguments
    /// - `prefix`: Some [`FnMut`] closure that generates [`ToTokens`] which, in turn, generates
    ///   a prefix name for every tuple.
    /// - `iter`: Some [`IntoIterator`] yielding something [`ToTokens`] that generates each item
    ///   to put in the tuple.
    pub fn parens(prefix: &'a F, iter: impl IntoIterator<IntoIter = I>) -> Self { Self::new(Delim::Rust(Delimiter::Parenthesis), prefix, iter) }

    /// Constructor for the TupleSplitter that uses chevrons.
    ///
    /// # Arguments
    /// - `prefix`: Some [`FnMut`] closure that generates [`ToTokens`] which, in turn, generates
    ///   a prefix name for every tuple.
    /// - `iter`: Some [`IntoIterator`] yielding something [`ToTokens`] that generates each item
    ///   to put in the tuple.
    pub fn chevrons(prefix: &'a F, iter: impl IntoIterator<IntoIter = I>) -> Self { Self::new(Delim::Chevrons, prefix, iter) }
}

// ToTokens
impl<'a, F: Fn(usize) -> FT, I: Clone + Iterator<Item = IT>, FT: ToTokens, IT: Clone + ToTokens> ToTokens for TupleSplitter<'a, F, I, IT> {
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        let Self(delim, prefix, prev_last, iter) = self;
        let mut iter = iter.clone();

        // BASE BASE CASE: Crash if there is no first element
        let first = prev_last.clone().or_else(|| iter.next()).unwrap_or_else(|| panic!("Please provide at least one element to `TupleSplitter`"));

        // BASE CASE: If there is only one element in the iterator, then just yield it no tuples.
        let Some(mut next) = iter.next() else {
            first.to_tokens(tokens);
            return;
        };
        let mut res = TokenStream2::new();
        first.to_tokens(&mut res);

        // Then, continue adding the elements that we can add to the tuple for sure
        for i in 2..MAX_TUPLE_SIZE {
            res.extend([Punct::new(',', Spacing::Alone)]);
            next.to_tokens(&mut res);
            next = match iter.next() {
                Some(n) => n,
                None => {
                    // That was the last item, generate the tuple!
                    prefix(i).to_tokens(tokens);
                    delim.to_tokens(res, tokens);
                    return;
                },
            };
        }

        // If we got here, then there is a sixteenth item. Write it or do we recurse?
        res.extend([Punct::new(',', Spacing::Alone)]);
        if iter.peek().is_some() {
            // Recurse
            Self(*delim, prefix, Some(next), iter).to_tokens(&mut res);
        } else {
            // Just write
            next.to_tokens(&mut res);
        }

        // Write the whole tuple now
        prefix(MAX_TUPLE_SIZE).to_tokens(tokens);
        delim.to_tokens(res, tokens);
    }
}





/***** TESTS *****/
#[cfg(test)]
mod tests {
    use proc_macro2::Span;
    use syn::Ident;

    use super::*;

    #[test]
    fn tuple_splitter() {
        assert_eq!(TupleSplitter::parens(&|_| TokenStream2::new(), 0..4).into_token_stream().to_string(), "(0i32 , 1i32 , 2i32 , 3i32)");
        assert_eq!(
            TupleSplitter::parens(&|_| TokenStream2::new(), 0..16).into_token_stream().to_string(),
            "(0i32 , 1i32 , 2i32 , 3i32 , 4i32 , 5i32 , 6i32 , 7i32 , 8i32 , 9i32 , 10i32 , 11i32 , 12i32 , 13i32 , 14i32 , 15i32)"
        );
        assert_eq!(
            TupleSplitter::parens(&|_| TokenStream2::new(), 0..17).into_token_stream().to_string(),
            "(0i32 , 1i32 , 2i32 , 3i32 , 4i32 , 5i32 , 6i32 , 7i32 , 8i32 , 9i32 , 10i32 , 11i32 , 12i32 , 13i32 , 14i32 , (15i32 , 16i32))"
        );
        assert_eq!(
            TupleSplitter::parens(&|_| TokenStream2::new(), 0..31).into_token_stream().to_string(),
            "(0i32 , 1i32 , 2i32 , 3i32 , 4i32 , 5i32 , 6i32 , 7i32 , 8i32 , 9i32 , 10i32 , 11i32 , 12i32 , 13i32 , 14i32 , (15i32 , 16i32 , 17i32 \
             , 18i32 , 19i32 , 20i32 , 21i32 , 22i32 , 23i32 , 24i32 , 25i32 , 26i32 , 27i32 , 28i32 , 29i32 , 30i32))"
        );
        assert_eq!(
            TupleSplitter::parens(&|_| TokenStream2::new(), 0..32).into_token_stream().to_string(),
            "(0i32 , 1i32 , 2i32 , 3i32 , 4i32 , 5i32 , 6i32 , 7i32 , 8i32 , 9i32 , 10i32 , 11i32 , 12i32 , 13i32 , 14i32 , (15i32 , 16i32 , 17i32 \
             , 18i32 , 19i32 , 20i32 , 21i32 , 22i32 , 23i32 , 24i32 , 25i32 , 26i32 , 27i32 , 28i32 , 29i32 , (30i32 , 31i32)))"
        );
        assert_eq!(
            TupleSplitter::parens(&|i| Ident::new(&format!("Error{i}"), Span::call_site()), 0..17).into_token_stream().to_string(),
            "Error16 (0i32 , 1i32 , 2i32 , 3i32 , 4i32 , 5i32 , 6i32 , 7i32 , 8i32 , 9i32 , 10i32 , 11i32 , 12i32 , 13i32 , 14i32 , Error2 (15i32 , \
             16i32))"
        );
        assert_eq!(TupleSplitter::chevrons(&|_| TokenStream2::new(), 0..4).into_token_stream().to_string(), "< 0i32 , 1i32 , 2i32 , 3i32 >");
    }
}

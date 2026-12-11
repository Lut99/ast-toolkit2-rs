//  BRANCH FINDER.rs
//    by Lut99
//
//  Description:
//!   Counterpart to [`TupleSplitter](super::tuple_splitter::TupleSplitter)
//!   that finds a specific instantiation of an enum branch.
//

use proc_macro2::TokenStream as TokenStream2;
use quote::{ToTokens, quote};

use super::tuple_splitter::MAX_TUPLE_SIZE;


/***** LIBRARY *****/
/// Instantiates a [tuple-splitted](super::tuple_splitter::TupleSplitter) branch of a sequence.
///
/// Note that this splitter is one-shot due to the mutating nature of iterators.
pub struct BranchFinder<P, B, T>(usize, usize, P, B, T);

// Constructors
impl<P, B, T> BranchFinder<P, B, T> {
    /// Constructor for the BranchFinder.
    ///
    /// # Arguments
    /// - `count`: The specific branch in the tuple-splitted sequence of things that actually needs
    ///   to be instantiated.
    /// - `total`: The total number of branches in the sequence.
    /// - `prefix`: Some [`Fn`] closure that generates [`ToTokens`] which, in turn, generates
    ///   a prefix name for every type.
    /// - `branch`: Some [`Fn`] closure that generates [`ToTokens`] which, in turn, generates
    ///   a prefix name for the branch.
    /// - `inst`: The specific instance being constructed.
    #[inline(always)]
    pub const fn new(count: usize, total: usize, prefix: P, branch: B, inst: T) -> Self { Self(count, total, prefix, branch, inst) }
}

// ToTokens
impl<P: Fn(usize) -> PT, B: Fn(usize) -> BT, T: ToTokens, PT: ToTokens, BT: ToTokens> ToTokens for BranchFinder<P, B, T> {
    #[inline]
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        let Self(count, total, prefix, branch, inst) = self;
        let (count, mut total) = (*count, *total);

        // If the total and count are both 1, don't wrap!!
        if count == 1 && total == 1 {
            inst.to_tokens(tokens);
            return;
        }

        // Compute properties
        let outer_tuples_count = if count > MAX_TUPLE_SIZE { count / (MAX_TUPLE_SIZE - 1) } else { 0 };
        let inner_tuple_one_idx = if count > MAX_TUPLE_SIZE { count - (MAX_TUPLE_SIZE - 1) * outer_tuples_count } else { count };
        total -= (MAX_TUPLE_SIZE - 1) * outer_tuples_count;
        let inner_tuple_len = total.min(MAX_TUPLE_SIZE);

        // Add the innermost enum name & branch, then the instantiation
        let mut res = if inner_tuple_len == 1 && inner_tuple_one_idx == 1 {
            // Note: if we would generate something of length 1, don't
            inst.into_token_stream()
        } else {
            let p = prefix(inner_tuple_len);
            let b = branch(inner_tuple_one_idx);
            quote! { #p::#b(#inst) }
        };

        // Then add all outer tuples
        let p = prefix(MAX_TUPLE_SIZE);
        let b = branch(MAX_TUPLE_SIZE);
        for _ in 0..outer_tuples_count {
            res = quote! { #p::#b(#res) }
        }
        tokens.extend(res);
    }
}





/***** TESTS *****/
#[cfg(test)]
mod tests {
    use proc_macro2::Span;
    use syn::Ident;

    use super::*;

    #[test]
    fn branch_finder() {
        assert_eq!(
            BranchFinder::new(
                1,
                1,
                |i| Ident::new(&format!("Enum{i}"), Span::call_site()),
                |i| Ident::new(&format!("Branch{i}"), Span::call_site()),
                Ident::new("err", Span::call_site()),
            )
            .into_token_stream()
            .to_string(),
            "err"
        );
        assert_eq!(
            BranchFinder::new(
                2,
                3,
                |i| Ident::new(&format!("Enum{i}"), Span::call_site()),
                |i| Ident::new(&format!("Branch{i}"), Span::call_site()),
                Ident::new("err", Span::call_site()),
            )
            .into_token_stream()
            .to_string(),
            "Enum3 :: Branch2 (err)"
        );
        assert_eq!(
            BranchFinder::new(
                5,
                16,
                |i| Ident::new(&format!("Enum{i}"), Span::call_site()),
                |i| Ident::new(&format!("Branch{i}"), Span::call_site()),
                Ident::new("err", Span::call_site()),
            )
            .into_token_stream()
            .to_string(),
            "Enum16 :: Branch5 (err)"
        );
        assert_eq!(
            BranchFinder::new(
                5,
                17,
                |i| Ident::new(&format!("Enum{i}"), Span::call_site()),
                |i| Ident::new(&format!("Branch{i}"), Span::call_site()),
                Ident::new("err", Span::call_site()),
            )
            .into_token_stream()
            .to_string(),
            "Enum16 :: Branch5 (err)"
        );
        assert_eq!(
            BranchFinder::new(
                16,
                16,
                |i| Ident::new(&format!("Enum{i}"), Span::call_site()),
                |i| Ident::new(&format!("Branch{i}"), Span::call_site()),
                Ident::new("err", Span::call_site()),
            )
            .into_token_stream()
            .to_string(),
            "Enum16 :: Branch16 (err)"
        );
        assert_eq!(
            BranchFinder::new(
                17,
                17,
                |i| Ident::new(&format!("Enum{i}"), Span::call_site()),
                |i| Ident::new(&format!("Branch{i}"), Span::call_site()),
                Ident::new("err", Span::call_site()),
            )
            .into_token_stream()
            .to_string(),
            "Enum16 :: Branch16 (Enum2 :: Branch2 (err))"
        );
        assert_eq!(
            BranchFinder::new(
                17,
                18,
                |i| Ident::new(&format!("Enum{i}"), Span::call_site()),
                |i| Ident::new(&format!("Branch{i}"), Span::call_site()),
                Ident::new("err", Span::call_site()),
            )
            .into_token_stream()
            .to_string(),
            "Enum16 :: Branch16 (Enum3 :: Branch2 (err))"
        );
        assert_eq!(
            BranchFinder::new(
                31,
                31,
                |i| Ident::new(&format!("Enum{i}"), Span::call_site()),
                |i| Ident::new(&format!("Branch{i}"), Span::call_site()),
                Ident::new("err", Span::call_site()),
            )
            .into_token_stream()
            .to_string(),
            "Enum16 :: Branch16 (Enum16 :: Branch16 (err))"
        );
    }
}

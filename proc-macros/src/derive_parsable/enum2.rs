//  ENUM v2.rs
//    by Lut99
//
//  Description:
//!   Abstracts over all enum implementations.
//

use proc_macro2::TokenStream as TokenStream2;
use quote::{ToTokens, quote};
use syn::Error;

use super::Complete;
use super::as_ty::AsTyImpl;
use super::attrs::OuterAttr;
use super::aux::VariantInfo;
use super::branch2::BranchImpl;


/***** SUBDIVISIONS *****/
/// Generates the formatter type for [`TermImpl`].
pub struct FmtTyImpl<'a, 'c, 'f>(&'a EnumImpl<'c, 'f>);
impl<'a, 'c, 'f> ToTokens for FmtTyImpl<'a, 'c, 'f> {
    #[inline]
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        match self.0 {
            EnumImpl::AsTy(at) => at.fmt_ty().to_tokens(tokens),
            EnumImpl::Branch(b) => b.fmt_ty().to_tokens(tokens),
        }
    }
}

/// Generates the error type for [`TermImpl`].
pub struct ErrTyImpl<'a, 'c, 'f>(&'a EnumImpl<'c, 'f>);
impl<'a, 'c, 'f> ToTokens for ErrTyImpl<'a, 'c, 'f> {
    #[inline]
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        match self.0 {
            EnumImpl::AsTy(at) => at.err_ty().to_tokens(tokens),
            EnumImpl::Branch(b) => b.err_ty().to_tokens(tokens),
        }
    }
}



/// Generates the formatter constructor for [`TermImpl`].
pub struct ExpectsImpl<'a, 'c, 'f>(&'a EnumImpl<'c, 'f>);
impl<'a, 'c, 'f> ToTokens for ExpectsImpl<'a, 'c, 'f> {
    #[inline(always)]
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        match self.0 {
            EnumImpl::AsTy(at) => at.expects_impl().to_tokens(tokens),
            EnumImpl::Branch(b) => b.expects_impl().to_tokens(tokens),
        }
    }
}

/// Generates the parser implementation for [`TermImpl`].
pub struct ParseImpl<'a, 'c, 'f>(&'a EnumImpl<'c, 'f>);
impl<'a, 'c, 'f> ToTokens for ParseImpl<'a, 'c, 'f> {
    #[inline(always)]
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        match self.0 {
            EnumImpl::AsTy(at) => {
                let parse_impl = at.parse_impl().into_token_stream();
                tokens.extend(quote! { ::std::result::Result::Ok({#parse_impl}) });
            },
            EnumImpl::Branch(b) => b.parse_impl().to_tokens(tokens),
        }
    }
}





/***** LIBRARY *****/
/// Helper struct for generating any struct parser.
pub enum EnumImpl<'c, 'f> {
    AsTy(AsTyImpl<'c, 'f>),
    Branch(BranchImpl<'c, 'f>),
}

// Constructors
impl<'c, 'f> EnumImpl<'c, 'f> {
    /// Constructor for a EnumImpl.
    ///
    /// # Arguments
    /// - `complete`: Whether the type must consume the entire input or not.
    /// - `recursive`: Whether the main type does auxillary type erasure or not.
    /// - `attrs`: The set of [`OuterAttr`]ibutes to scan and decide if we need to build a
    ///   TermImpl.
    /// - `vars`: The set of [`VariantInfo`]s of the variants to generate for.
    #[inline]
    pub fn new(complete: Complete<'c>, recursive: bool, attrs: &'f [OuterAttr], vars: &'f [VariantInfo]) -> Result<Self, Error> {
        if let Some(as_ty) = AsTyImpl::new(complete, recursive, attrs) {
            Ok(Self::AsTy(as_ty))
        } else if let Some(seq) = BranchImpl::new(complete, recursive, attrs, vars)? {
            Ok(Self::Branch(seq))
        } else {
            panic!("Should never happen!")
        }
    }
}

// Subdivisions - Types
impl<'c, 'f> EnumImpl<'c, 'f> {
    /// Generates the type of the formatter for this EnumImpl.
    #[inline(always)]
    pub const fn fmt_ty(&self) -> FmtTyImpl<'_, 'c, 'f> { FmtTyImpl(self) }

    /// The type of the error for this implementation.
    #[inline(always)]
    pub const fn err_ty(&self) -> ErrTyImpl<'_, 'c, 'f> { ErrTyImpl(self) }
}

// Subdivisions - Impls
impl<'c, 'f> EnumImpl<'c, 'f> {
    /// Generates the `expects()`-impl for this EnumImpl.
    #[inline(always)]
    pub fn expects_impl(&self) -> ExpectsImpl<'_, 'c, 'f> { ExpectsImpl(self) }

    /// Generates the `parse()`-impl for this EnumImpl.
    #[inline(always)]
    pub const fn parse_impl(&self) -> ParseImpl<'_, 'c, 'f> { ParseImpl(self) }
}

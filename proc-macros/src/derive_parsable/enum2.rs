//  ENUM v2.rs
//    by Lut99
//
//  Description:
//!   Abstracts over all enum implementations.
//

use proc_macro2::TokenStream as TokenStream2;
use quote::ToTokens;
use syn::Error;

use super::as_ty::AsTyImpl;
use super::attrs::OuterAttr;
use super::aux::VariantInfo;
use super::branch2::BranchImpl;


/***** SUBDIVISIONS *****/
/// Generates the formatter type for [`TermImpl`].
pub struct FmtTyImpl<'a, 'f>(&'a EnumImpl<'f>);
impl<'a, 'f> ToTokens for FmtTyImpl<'a, 'f> {
    #[inline]
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        match self.0 {
            EnumImpl::AsTy(at) => at.fmt_ty().to_tokens(tokens),
            EnumImpl::Branch(b) => b.fmt_ty().to_tokens(tokens),
        }
    }
}

/// Generates the error type for [`TermImpl`].
pub struct ErrTyImpl<'a, 'f>(&'a EnumImpl<'f>);
impl<'a, 'f> ToTokens for ErrTyImpl<'a, 'f> {
    #[inline]
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        match self.0 {
            EnumImpl::AsTy(at) => at.err_ty().to_tokens(tokens),
            EnumImpl::Branch(b) => b.err_ty().to_tokens(tokens),
        }
    }
}



/// Generates the formatter constructor for [`TermImpl`].
pub struct ExpectsImpl<'a, 'f>(&'a EnumImpl<'f>);
impl<'a, 'f> ToTokens for ExpectsImpl<'a, 'f> {
    #[inline(always)]
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        match self.0 {
            EnumImpl::AsTy(at) => at.expects_impl().to_tokens(tokens),
            EnumImpl::Branch(b) => b.expects_impl().to_tokens(tokens),
        }
    }
}

/// Generates the parser implementation for [`TermImpl`].
pub struct ParseImpl<'a, 'f>(&'a EnumImpl<'f>);
impl<'a, 'f> ToTokens for ParseImpl<'a, 'f> {
    #[inline(always)]
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        match self.0 {
            EnumImpl::AsTy(at) => at.parse_impl().to_tokens(tokens),
            EnumImpl::Branch(b) => b.parse_impl().to_tokens(tokens),
        }
    }
}





/***** LIBRARY *****/
/// Helper struct for generating any struct parser.
pub enum EnumImpl<'f> {
    AsTy(AsTyImpl<'f>),
    Branch(BranchImpl<'f>),
}

// Constructors
impl<'f> EnumImpl<'f> {
    /// Constructor for a EnumImpl.
    ///
    /// # Arguments
    /// - `recursive`: Whether the main type does auxillary type erasure or not.
    /// - `attrs`: The set of [`OuterAttr`]ibutes to scan and decide if we need to build a
    ///   TermImpl.
    /// - `vars`: The set of [`VariantInfo`]s of the variants to generate for.
    #[inline]
    pub fn new(recursive: bool, attrs: &'f [OuterAttr], vars: &'f [VariantInfo]) -> Result<Self, Error> {
        if let Some(as_ty) = AsTyImpl::new(recursive, attrs) {
            Ok(Self::AsTy(as_ty))
        } else if let Some(seq) = BranchImpl::new(recursive, attrs, vars)? {
            Ok(Self::Branch(seq))
        } else {
            panic!("Should never happen!")
        }
    }
}

// Subdivisions - Types
impl<'f> EnumImpl<'f> {
    /// Generates the type of the formatter for this EnumImpl.
    #[inline(always)]
    pub const fn fmt_ty(&self) -> FmtTyImpl<'_, 'f> { FmtTyImpl(self) }

    /// The type of the error for this implementation.
    #[inline(always)]
    pub const fn err_ty(&self) -> ErrTyImpl<'_, 'f> { ErrTyImpl(self) }
}

// Subdivisions - Impls
impl<'f> EnumImpl<'f> {
    /// Generates the `expects()`-impl for this EnumImpl.
    #[inline(always)]
    pub fn expects_impl(&self) -> ExpectsImpl<'_, 'f> { ExpectsImpl(self) }

    /// Generates the `parse()`-impl for this EnumImpl.
    #[inline(always)]
    pub const fn parse_impl(&self) -> ParseImpl<'_, 'f> { ParseImpl(self) }
}

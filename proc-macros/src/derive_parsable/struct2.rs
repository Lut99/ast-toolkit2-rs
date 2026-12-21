//  STRUCT v2.rs
//    by Lut99
//
//  Description:
//!   Abstracts over all struct implementations.
//

use proc_macro2::TokenStream as TokenStream2;
use quote::ToTokens;
use syn::{Error, Ident};

use super::Complete;
use super::as_ty::AsTyImpl;
use super::attrs::StructAttribute;
use super::aux::{FieldInfo, StructTy};
use super::seq2::SeqImpl;
use super::term2::TermImpl;


/***** SUBDIVISIONS *****/
/// Generates the formatter type for [`TermImpl`].
#[derive(Clone)]
pub struct FmtTyImpl<'a, 'c, 'f>(&'a StructImpl<'c, 'f>);
impl<'a, 'c, 'f> ToTokens for FmtTyImpl<'a, 'c, 'f> {
    #[inline]
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        match self.0 {
            StructImpl::Term(t) => t.fmt_ty().to_tokens(tokens),
            StructImpl::AsTy(at) => at.fmt_ty().to_tokens(tokens),
            StructImpl::Seq(s) => s.fmt_ty().to_tokens(tokens),
        }
    }
}

/// Generates the error type for [`TermImpl`].
#[derive(Clone)]
pub struct ErrTyImpl<'a, 'c, 'f>(&'a StructImpl<'c, 'f>);
impl<'a, 'c, 'f> ToTokens for ErrTyImpl<'a, 'c, 'f> {
    #[inline]
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        match self.0 {
            StructImpl::Term(t) => t.err_ty().to_tokens(tokens),
            StructImpl::AsTy(at) => at.err_ty().to_tokens(tokens),
            StructImpl::Seq(s) => s.err_ty().to_tokens(tokens),
        }
    }
}



/// Generates the formatter constructor for [`TermImpl`].
#[derive(Clone)]
pub struct ExpectsImpl<'a, 'c, 'f>(&'a StructImpl<'c, 'f>);
impl<'a, 'c, 'f> ToTokens for ExpectsImpl<'a, 'c, 'f> {
    #[inline(always)]
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        match self.0 {
            StructImpl::Term(t) => t.expects_impl().to_tokens(tokens),
            StructImpl::AsTy(at) => at.expects_impl().to_tokens(tokens),
            StructImpl::Seq(s) => s.expects_impl().to_tokens(tokens),
        }
    }
}

/// Generates the parser implementation for [`TermImpl`].
pub struct ParseImpl<'a, 'b, 'c, 'f>(Option<&'a Ident>, &'b StructImpl<'c, 'f>);
impl<'a, 'b, 'c, 'f> ToTokens for ParseImpl<'a, 'b, 'c, 'f> {
    #[inline(always)]
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        match self.1 {
            StructImpl::Term(t) => t.parse_impl(self.0).to_tokens(tokens),
            StructImpl::AsTy(at) => at.parse_impl().to_tokens(tokens),
            StructImpl::Seq(s) => s.parse_impl(self.0).to_tokens(tokens),
        }
    }
}





/***** LIBRARY *****/
/// Helper struct for generating any struct parser.
pub enum StructImpl<'c, 'f> {
    Term(TermImpl<'c, 'f>),
    AsTy(AsTyImpl<'c, 'f>),
    Seq(SeqImpl<'c, 'f>),
}

// Constructors
impl<'c, 'f> StructImpl<'c, 'f> {
    /// Constructor for a StructImpl.
    ///
    /// # Arguments
    /// - `recursive`: Set if this type is recursive and we're doing type erasure.
    /// - `attrs`: The set of [`OuterAttr`]ibutes to scan and decide if we need to build a
    ///   TermImpl.
    /// - `struct_ty`: The [`StructTy`] encoding what kind of struct syntax was used.
    /// - `fields`: The set of [`Fields`] of the variant/struct to generate for.
    #[inline]
    pub fn new<A: StructAttribute>(
        complete: Complete<'c>,
        recursive: bool,
        attrs: &'f [A],
        struct_ty: StructTy,
        fields: &'f [FieldInfo],
    ) -> Result<Self, Error> {
        if let Some(term) = TermImpl::new(complete, attrs, struct_ty, fields)? {
            Ok(Self::Term(term))
        } else if let Some(as_ty) = AsTyImpl::new(complete, recursive, attrs) {
            Ok(Self::AsTy(as_ty))
        } else if let Some(seq) = SeqImpl::new(complete, recursive, attrs, struct_ty, fields) {
            Ok(Self::Seq(seq))
        } else {
            panic!("Should never happen!")
        }
    }
}

// Subdivisions - Types
impl<'c, 'f> StructImpl<'c, 'f> {
    /// Generates the type of the formatter for this StructImpl.
    #[inline(always)]
    pub const fn fmt_ty(&self) -> FmtTyImpl<'_, 'c, 'f> { FmtTyImpl(self) }

    /// The type of the error for this implementation.
    #[inline(always)]
    pub const fn err_ty(&self) -> ErrTyImpl<'_, 'c, 'f> { ErrTyImpl(self) }
}

// Subdivisions - Impls
impl<'c, 'f> StructImpl<'c, 'f> {
    /// Generates the `expects()`-impl for this StructImpl.
    #[inline(always)]
    pub fn expects_impl(&self) -> ExpectsImpl<'_, 'c, 'f> { ExpectsImpl(self) }

    /// Generates the `parse()`-impl for this StructImpl.
    ///
    /// # Arguments
    /// - `extra_path`: If given, then this is the identifier of a variant to construct `self`
    ///   with.
    #[inline(always)]
    pub const fn parse_impl<'p>(&self, extra_path: Option<&'p Ident>) -> ParseImpl<'p, '_, 'c, 'f> { ParseImpl(extra_path, self) }
}

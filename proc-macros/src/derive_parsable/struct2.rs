//  STRUCT v2.rs
//    by Lut99
//
//  Description:
//!   Abstracts over all struct implementations.
//

use proc_macro2::TokenStream as TokenStream2;
use quote::ToTokens;
use syn::{Error, Ident};

use super::as_ty::AsTyImpl;
use super::attrs::StructAttribute;
use super::aux::{FieldInfo, StructTy};
use super::lit2::LitImpl;
use super::seq2::SeqImpl;
use super::term2::TermImpl;


/***** SUBDIVISIONS *****/
/// Generates the formatter type for [`TermImpl`].
pub struct FmtTyImpl<'a, 'f>(&'a StructImpl<'f>);
impl<'a, 'f> ToTokens for FmtTyImpl<'a, 'f> {
    #[inline]
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        match self.0 {
            StructImpl::Term(t) => t.fmt_ty().to_tokens(tokens),
            StructImpl::Lit(l) => l.fmt_ty().to_tokens(tokens),
            StructImpl::AsTy(at) => at.fmt_ty().to_tokens(tokens),
            StructImpl::Seq(s) => s.fmt_ty().to_tokens(tokens),
        }
    }
}

/// Generates the error type for [`TermImpl`].
pub struct ErrTyImpl<'a, 'f>(&'a StructImpl<'f>);
impl<'a, 'f> ToTokens for ErrTyImpl<'a, 'f> {
    #[inline]
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        match self.0 {
            StructImpl::Term(t) => t.err_ty().to_tokens(tokens),
            StructImpl::Lit(l) => l.err_ty().to_tokens(tokens),
            StructImpl::AsTy(at) => at.err_ty().to_tokens(tokens),
            StructImpl::Seq(s) => s.err_ty().to_tokens(tokens),
        }
    }
}



/// Generates the formatter constructor for [`TermImpl`].
pub struct ExpectsImpl<'a, 'f>(&'a StructImpl<'f>);
impl<'a, 'f> ToTokens for ExpectsImpl<'a, 'f> {
    #[inline(always)]
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        match self.0 {
            StructImpl::Term(t) => t.expects_impl().to_tokens(tokens),
            StructImpl::Lit(l) => l.expects_impl().to_tokens(tokens),
            StructImpl::AsTy(at) => at.expects_impl().to_tokens(tokens),
            StructImpl::Seq(s) => s.expects_impl().to_tokens(tokens),
        }
    }
}

/// Generates the parser implementation for [`TermImpl`].
pub struct ParseImpl<'a, 'b, 'f>(Option<&'a Ident>, &'b StructImpl<'f>);
impl<'a, 'b, 'f> ToTokens for ParseImpl<'a, 'b, 'f> {
    #[inline(always)]
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        match self.1 {
            StructImpl::Term(t) => t.parse_impl(self.0).to_tokens(tokens),
            StructImpl::Lit(l) => l.parse_impl(self.0).to_tokens(tokens),
            StructImpl::AsTy(at) => at.parse_impl().to_tokens(tokens),
            StructImpl::Seq(s) => s.parse_impl(self.0).to_tokens(tokens),
        }
    }
}





/***** LIBRARY *****/
/// Helper struct for generating any struct parser.
pub enum StructImpl<'f> {
    Term(TermImpl<'f>),
    Lit(LitImpl<'f>),
    AsTy(AsTyImpl<'f>),
    Seq(SeqImpl<'f>),
}

// Constructors
impl<'f> StructImpl<'f> {
    /// Constructor for a StructImpl.
    ///
    /// # Arguments
    /// - `recursive`: Set if this type is recursive and we're doing type erasure.
    /// - `attrs`: The set of [`OuterAttr`]ibutes to scan and decide if we need to build a
    ///   TermImpl.
    /// - `struct_ty`: The [`StructTy`] encoding what kind of struct syntax was used.
    /// - `fields`: The set of [`Fields`] of the variant/struct to generate for.
    #[inline]
    pub fn new<A: StructAttribute>(recursive: bool, attrs: &'f [A], struct_ty: StructTy, fields: &'f [FieldInfo]) -> Result<Self, Error> {
        if let Some(term) = TermImpl::new(attrs, struct_ty, fields)? {
            Ok(Self::Term(term))
        } else if let Some(lit) = LitImpl::new(attrs, struct_ty, fields)? {
            Ok(Self::Lit(lit))
        } else if let Some(as_ty) = AsTyImpl::new(recursive, attrs) {
            Ok(Self::AsTy(as_ty))
        } else if let Some(seq) = SeqImpl::new(recursive, attrs, struct_ty, fields) {
            Ok(Self::Seq(seq))
        } else {
            panic!("Should never happen!")
        }
    }
}

// Subdivisions - Types
impl<'f> StructImpl<'f> {
    /// Generates the type of the formatter for this StructImpl.
    #[inline(always)]
    pub const fn fmt_ty(&self) -> FmtTyImpl<'_, 'f> { FmtTyImpl(self) }

    /// The type of the error for this implementation.
    #[inline(always)]
    pub const fn err_ty(&self) -> ErrTyImpl<'_, 'f> { ErrTyImpl(self) }
}

// Subdivisions - Impls
impl<'f> StructImpl<'f> {
    /// Generates the `expects()`-impl for this StructImpl.
    #[inline(always)]
    pub fn expects_impl(&self) -> ExpectsImpl<'_, 'f> { ExpectsImpl(self) }

    /// Generates the `parse()`-impl for this StructImpl.
    ///
    /// # Arguments
    /// - `extra_path`: If given, then this is the identifier of a variant to construct `self`
    ///   with.
    #[inline(always)]
    pub const fn parse_impl<'p>(&self, extra_path: Option<&'p Ident>) -> ParseImpl<'p, '_, 'f> { ParseImpl(extra_path, self) }
}

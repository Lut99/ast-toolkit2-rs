//  AS TYPE.rs
//    by Lut99
//
//  Description:
//!   Implements generators for parsers that first parse another type, then this type.
//

use std::borrow::Cow;

use proc_macro2::{Span, TokenStream as TokenStream2};
use quote::{ToTokens, quote};
use syn::{Error, Ident, LitStr, Type};

use super::attrs::StructAttribute;
use super::aux::{FieldInfo, StructTy};


/***** HELPERS *****/
#[derive(Clone, Copy)]
enum ExpectsStringOrFormatter<'f> {
    Expects(&'f LitStr),
    Formatter(&'f Type),
}





/***** SUBDIVISIONS *****/
/// Generates the formatter type for [`AsTyImpl`].
pub struct FmtTyImpl<'f>(ExpectsStringOrFormatter<'f>);
impl<'f> ToTokens for FmtTyImpl<'f> {
    #[inline]
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        match self.0 {
            ExpectsStringOrFormatter::Expects(_) => tokens.extend(quote! { &'static ::std::primitive::str }),
            ExpectsStringOrFormatter::Formatter(ty) => {
                tokens.extend(quote! { <#ty as ::ast_toolkit2::nibble::Parsable<::std::primitive::u8>>::Formatter })
            },
        }
    }
}

/// Generates the error type for [`AsTyImpl`].
pub struct ErrTyImpl<'f>(&'f Type, bool);
impl<'f> ToTokens for ErrTyImpl<'f> {
    #[inline]
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        let ty = self.0;
        if self.1 {
            // Wrap it in the TryAs error
            tokens.extend(quote! { ::ast_toolkit2::nibble::macros::TryAsError<<#ty as ::ast_toolkit2::nibble::Parsable<::std::primitive::u8>>::Error, <Self as ::std::convert::TryFrom<#ty>>::Error> });
        } else {
            tokens.extend(quote! { <#ty as ::ast_toolkit2::nibble::Parsable<::std::primitive::u8>>::Error });
        }
    }
}



/// Generates the formatter constructor for [`AsTyImpl`].
pub struct ExpectsImpl<'f>(ExpectsStringOrFormatter<'f>);
impl<'f> ToTokens for ExpectsImpl<'f> {
    #[inline(always)]
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        match self.0 {
            ExpectsStringOrFormatter::Expects(e) => e.to_tokens(tokens),
            ExpectsStringOrFormatter::Formatter(ty) => {
                tokens.extend(quote! { <#ty as ::ast_toolkit2::nibble::Parsable<::std::primitive::u8>>::expects() })
            },
        }
    }
}

/// Generates the parser implementation for [`AsTyImpl`].
pub struct ParseImpl<'a, 'f>(&'a AsTyImpl<'f>);
impl<'a, 'f> ToTokens for ParseImpl<'a, 'f> {
    #[inline(always)]
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        // Write the other parse
        let ty = self.0.parsed_ty;
        if self.0.try_as {
            tokens.extend(quote! {
                let (res, rem) = ::ast_toolkit2::nibble::error::ResultExt::map_nerr(
                    <#ty as ::ast_toolkit2::nibble::Parsable<::std::primitive::u8>>::parse(rem),
                    ::ast_toolkit2::nibble::macros::TryAsError::Parse
                )?;
            });
        } else {
            tokens.extend(quote! {
                let (res, rem) = <#ty as ::ast_toolkit2::nibble::Parsable<::std::primitive::u8>>::parse(rem)?;
            });
        }

        // Write the conversion
        if self.0.try_as {
            tokens.extend(quote! {
                let res = ::std::result::Result::map_err(
                    <Self as ::std::convert::TryFrom<#ty>>::try_from(res),
                    ::ast_toolkit2::nibble::macros::TryAsError::TryAs
                )?;
            });
        } else {
            tokens.extend(quote! {
                let res = <Self as ::std::convert::From<#ty>>::from(res);
            });
        }

        // Build the final impl
        tokens.extend(quote! {
            (res, rem)
        })
    }
}





/***** LIBRARY *****/
/// Helper struct for generating terminal parsers.
pub struct AsTyImpl<'f> {
    expects:   ExpectsStringOrFormatter<'f>,
    parsed_ty: &'f Type,
    try_as:    bool,
}

// Constructors
impl<'f> AsTyImpl<'f> {
    /// Constructor for a AsTyImpl.
    ///
    /// # Arguments
    /// - `attrs`: The set of [`OuterAttr`]ibutes to scan and decide if we need to build a
    ///   AsTyImpl.
    #[inline]
    pub fn new<A: StructAttribute>(attrs: &'f [A]) -> Option<Self> {
        if let Some(parsed_ty) = A::has_as(attrs) {
            let expects =
                A::has_expects(attrs).map(ExpectsStringOrFormatter::Expects).unwrap_or_else(|| ExpectsStringOrFormatter::Formatter(parsed_ty));
            Some(Self { expects, parsed_ty, try_as: false })
        } else if let Some(parsed_ty) = A::has_try_as(attrs) {
            let expects =
                A::has_expects(attrs).map(ExpectsStringOrFormatter::Expects).unwrap_or_else(|| ExpectsStringOrFormatter::Formatter(parsed_ty));
            Some(Self { expects, parsed_ty, try_as: true })
        } else {
            None
        }
    }
}

// Subdivisions - Types
impl<'f> AsTyImpl<'f> {
    /// Generates the type of the formatter for this AsTyImpl.
    #[inline(always)]
    pub const fn fmt_ty(&self) -> FmtTyImpl<'f> { FmtTyImpl(self.expects) }

    /// The type of the error for this implementation.
    #[inline(always)]
    pub const fn err_ty(&self) -> ErrTyImpl<'f> { ErrTyImpl(self.parsed_ty, self.try_as) }
}

// Subdivisions - Impls
impl<'f> AsTyImpl<'f> {
    /// Generates the `expects()`-impl for this AsTyImpl.
    #[inline(always)]
    pub fn expects_impl(&self) -> ExpectsImpl<'_> { ExpectsImpl(self.expects) }

    /// Generates the `parse()`-impl for this AsTyImpl.
    #[inline(always)]
    pub const fn parse_impl(&self) -> ParseImpl<'_, 'f> { ParseImpl(self) }
}

//  AS TYPE.rs
//    by Lut99
//
//  Description:
//!   Implements generators for parsers that first parse another type, then this type.
//

use proc_macro2::TokenStream as TokenStream2;
use quote::{ToTokens, quote};
use syn::{Expr, Type};

use super::Complete;
use super::attrs::StructAttribute;


/***** HELPERS *****/
#[derive(Clone, Copy)]
enum ExpectsStringOrFormatter<'f> {
    Expects(&'f Expr),
    Formatter(&'f Type),
}





/***** SUBDIVISIONS *****/
/// Generates the formatter type for [`AsTyImpl`].
pub struct FmtTyImpl<'f>(bool, ExpectsStringOrFormatter<'f>);
impl<'f> ToTokens for FmtTyImpl<'f> {
    #[inline]
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        match self.1 {
            ExpectsStringOrFormatter::Expects(_) => tokens.extend(quote! { &'static ::std::primitive::str }),
            ExpectsStringOrFormatter::Formatter(ty) => {
                if self.0 {
                    tokens.extend(quote! { ::std::boxed::Box<dyn ::std::fmt::Display> })
                } else {
                    tokens.extend(quote! { <#ty as ::ast_toolkit2::nibble::Parsable<::std::primitive::u8>>::Formatter })
                }
            },
        }
    }
}

/// Generates the error type for [`AsTyImpl`].
pub struct ErrTyImpl<'f>(bool, &'f Type, bool);
impl<'f> ToTokens for ErrTyImpl<'f> {
    #[inline]
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        if self.0 {
            tokens.extend(quote! { ::ast_toolkit2::nibble::macros::DynError<::std::primitive::u8> });
            return;
        }
        let ty = self.1;
        if self.2 {
            // Wrap it in the TryAs error
            tokens.extend(quote! { ::ast_toolkit2::nibble::macros::TryAsError<<#ty as ::ast_toolkit2::nibble::Parsable<::std::primitive::u8>>::Error, <Self as ::std::convert::TryFrom<#ty>>::Error> });
        } else {
            tokens.extend(quote! { <#ty as ::ast_toolkit2::nibble::Parsable<::std::primitive::u8>>::Error });
        }
    }
}



/// Generates the formatter constructor for [`AsTyImpl`].
pub struct ExpectsImpl<'f>(bool, ExpectsStringOrFormatter<'f>);
impl<'f> ToTokens for ExpectsImpl<'f> {
    #[inline(always)]
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        match self.1 {
            ExpectsStringOrFormatter::Expects(e) => e.to_tokens(tokens),
            ExpectsStringOrFormatter::Formatter(ty) => {
                let res = quote! { <#ty as ::ast_toolkit2::nibble::Parsable<::std::primitive::u8>>::expects() };
                if self.0 {
                    tokens.extend(quote! { ::ast_toolkit2::nibble::macros::DynError::new(#res) });
                } else {
                    tokens.extend(res);
                }
            },
        }
    }
}

/// Generates the parser implementation for [`AsTyImpl`].
pub struct ParseImpl<'a, 'c, 'f>(&'a AsTyImpl<'c, 'f>);
impl<'a, 'c, 'f> ToTokens for ParseImpl<'a, 'c, 'f> {
    #[inline(always)]
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        // Write the other parse
        let ty = self.0.parsed_ty;
        let parse = if self.0.try_as {
            quote! {
                ::ast_toolkit2::nibble::error::ResultExt::map_nerr(
                    <#ty as ::ast_toolkit2::nibble::Parsable<::std::primitive::u8>>::parse(rem),
                    ::ast_toolkit2::nibble::macros::TryAsError::Parse
                )
            }
        } else {
            quote! {
                <#ty as ::ast_toolkit2::nibble::Parsable<::std::primitive::u8>>::parse(rem)
            }
        };
        let parse = if self.0.recursive {
            quote! {
                ::ast_toolkit2::nibble::error::ResultExt::map_nerr(
                    #parse,
                    ::ast_toolkit2::nibble::macros::DynError::new,
                )
            }
        } else {
            parse
        };
        tokens.extend(quote! {
            let (res, rem) = #parse?;
        });

        // Write the conversion
        if self.0.try_as {
            let conv = quote! {
                ::std::result::Result::map_err(
                    <Self as ::std::convert::TryFrom<#ty>>::try_from(res),
                    ::ast_toolkit2::nibble::macros::TryAsError::TryAs
                )
            };
            let conv = if self.0.recursive {
                quote! {
                    ::std::result::Result::map_err(
                        #conv,
                        ::ast_toolkit2::nibble::macros::DynError,
                    )
                }
            } else {
                conv
            };
            tokens.extend(quote! {
                let res = #conv?;
            })
        } else {
            tokens.extend(quote! {
                let res = <Self as ::std::convert::From<#ty>>::from(res);
            });
        }

        // Pop the completeleness test
        self.0.complete.to_tokens(tokens);

        // Build the final impl
        tokens.extend(quote! {
            (res, rem)
        })
    }
}





/***** LIBRARY *****/
/// Helper struct for generating terminal parsers.
pub struct AsTyImpl<'c, 'f> {
    complete:  Complete<'c>,
    recursive: bool,
    expects:   ExpectsStringOrFormatter<'f>,
    parsed_ty: &'f Type,
    try_as:    bool,
}

// Constructors
impl<'c, 'f> AsTyImpl<'c, 'f> {
    /// Constructor for a AsTyImpl.
    ///
    /// # Arguments
    /// - `recursive`: Whether the main type does auxillary type erasure or not.
    /// - `attrs`: The set of [`OuterAttr`]ibutes to scan and decide if we need to build a
    ///   AsTyImpl.
    #[inline]
    pub fn new<A: StructAttribute>(complete: Complete<'c>, recursive: bool, attrs: &'f [A]) -> Option<Self> {
        if let Some(parsed_ty) = A::has_as(attrs) {
            let expects =
                A::has_expects(attrs).map(ExpectsStringOrFormatter::Expects).unwrap_or_else(|| ExpectsStringOrFormatter::Formatter(parsed_ty));
            Some(Self { complete, recursive, expects, parsed_ty, try_as: false })
        } else if let Some(parsed_ty) = A::has_try_as(attrs) {
            let expects =
                A::has_expects(attrs).map(ExpectsStringOrFormatter::Expects).unwrap_or_else(|| ExpectsStringOrFormatter::Formatter(parsed_ty));
            Some(Self { complete, recursive, expects, parsed_ty, try_as: true })
        } else {
            None
        }
    }
}

// Subdivisions - Types
impl<'c, 'f> AsTyImpl<'c, 'f> {
    /// Generates the type of the formatter for this AsTyImpl.
    #[inline(always)]
    pub const fn fmt_ty(&self) -> FmtTyImpl<'f> { FmtTyImpl(self.recursive, self.expects) }

    /// The type of the error for this implementation.
    #[inline(always)]
    pub const fn err_ty(&self) -> ErrTyImpl<'f> { ErrTyImpl(self.recursive, self.parsed_ty, self.try_as) }
}

// Subdivisions - Impls
impl<'c, 'f> AsTyImpl<'c, 'f> {
    /// Generates the `expects()`-impl for this AsTyImpl.
    #[inline(always)]
    pub fn expects_impl(&self) -> ExpectsImpl<'_> { ExpectsImpl(self.recursive, self.expects) }

    /// Generates the `parse()`-impl for this AsTyImpl.
    #[inline(always)]
    pub const fn parse_impl(&self) -> ParseImpl<'_, 'c, 'f> { ParseImpl(self) }
}

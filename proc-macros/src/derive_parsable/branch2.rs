//  BRANCH v2.rs
//    by Lut99
//
//  Description:
//!   Implements a renewed parser generator for branching parsers that doesn't generate additional
//!   types.
//

use proc_macro2::{Span, TokenStream as TokenStream2};
use quote::{ToTokens, quote};
use syn::{Error, Expr, Ident};

use super::attrs::{OuterAttr, StructAttribute as _, VariantAttr};
use super::aux::{VariantInfo, tys};
use super::struct2::StructImpl;
use super::{Complete, Whitespace};


/***** SUBDIVISIONS *****/
/// Generates the formatter type for [`TermImpl`].
pub struct FmtTyImpl<'a, 'b, 'f>(tys::BranchFmt<'a, 'b, 'f>);
impl<'a, 'b, 'f> ToTokens for FmtTyImpl<'a, 'b, 'f> {
    #[inline(always)]
    fn to_tokens(&self, tokens: &mut TokenStream2) { self.0.ty().to_tokens(tokens) }
}

/// Generates the error type for [`TermImpl`].
pub struct ErrTyImpl<'a, 'f>(tys::BranchErr<'a, 'f>);
impl<'a, 'f> ToTokens for ErrTyImpl<'a, 'f> {
    #[inline(always)]
    fn to_tokens(&self, tokens: &mut TokenStream2) { self.0.ty().to_tokens(tokens) }
}



/// Generates the formatter constructor for [`TermImpl`].
pub struct ExpectsImpl<'a, 'b, 'f>(tys::BranchFmt<'a, 'b, 'f>);
impl<'a, 'b, 'f> ToTokens for ExpectsImpl<'a, 'b, 'f> {
    #[inline(always)]
    fn to_tokens(&self, tokens: &mut TokenStream2) { self.0.constr().to_tokens(tokens) }
}

/// Generates the parser implementation for [`TermImpl`].
pub struct ParseImpl<'a, 'c, 'f>(&'a BranchImpl<'c, 'f>);
impl<'a, 'c, 'f> ToTokens for ParseImpl<'a, 'c, 'f> {
    #[inline(always)]
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        // Initialize the initial variable
        tokens.extend(quote! { let mut not_enough: ::std::option::Option<(ast_toolkit2::nibble::error::Needed, ::ast_toolkit2::loc::Loc)> = ::std::option::Option::None; });

        // Generate try-branches for all variants
        let complete_impl = &self.0.complete;
        let err = tys::BranchErr(
            self.0.recursive,
            self.0.vars.into_iter().zip(&self.0.struct_impls).filter_map(|(i, s)| if !i.skip { Some(s) } else { None }).collect(),
        );
        let err_ident = Ident::new("err", Span::call_site());
        let mut i: usize = 0;
        for (var, struct_impl) in self.0.vars.into_iter().zip(&self.0.struct_impls) {
            // Skip is much easier here
            if var.skip {
                continue;
            }

            // Generate the branch
            let parse_impl = struct_impl.parse_impl(Some(&var.name));
            let err_ty = struct_impl.err_ty();
            let err_constr = err.constr(&err_ident, i);
            tokens.extend(quote! {
                let parser = || -> ::std::result::Result<(Self, ::ast_toolkit2::nibble::Slice<::std::primitive::u8>), ::ast_toolkit2::nibble::error::NibbleError<Self::Formatter, #err_ty>> {
                    ::std::result::Result::Ok({ #parse_impl })
                };
                match parser() {
                    ::std::result::Result::Ok((res, rem)) => {
                        #complete_impl
                        return ::std::result::Result::Ok((res, rem))
                    },
                    ::std::result::Result::Err(::ast_toolkit2::nibble::error::NibbleError::Unmatched(_, _)) => {},
                    ::std::result::Result::Err(::ast_toolkit2::nibble::error::NibbleError::NotEnough(_, needed, loc)) => {
                        ::ast_toolkit2::nibble::macros::merge_not_enough(&mut not_enough, (needed, loc));
                    },
                    #[allow(unreachable_code)]
                    ::std::result::Result::Err(::ast_toolkit2::nibble::error::NibbleError::Error(err)) => return ::std::result::Result::Err(::ast_toolkit2::nibble::error::NibbleError::Error(#err_constr)),
                }
            });

            // Keep track of the number of non-skipped branches
            i += 1;
        }

        // When finished and none matched, do the final error
        tokens.extend(quote! {
            if let ::std::option::Option::Some((needed, loc)) = not_enough {
                ::std::result::Result::Err(::ast_toolkit2::nibble::error::NibbleError::NotEnough(
                    <Self as ::ast_toolkit2::nibble::Parsable<::std::primitive::u8>>::expects(),
                    needed,
                    loc,
                ))
            } else {
                ::std::result::Result::Err(::ast_toolkit2::nibble::error::NibbleError::Unmatched(
                    <Self as ::ast_toolkit2::nibble::Parsable<::std::primitive::u8>>::expects(),
                    ::ast_toolkit2::nibble::Slice::error_loc(&rem),
                ))
            }
        });
    }
}





/***** LIBRARY *****/
/// Helper struct for generating any struct parser.
pub struct BranchImpl<'c, 'f> {
    /// Whether this parser must succeed in parsing all input or not.
    complete: Complete<'c>,
    /// Whether or not this impl is recursive.
    recursive: bool,
    /// Whether or not this impl has an expects-string.
    expects: Option<&'f Expr>,
    /// The list of variants to process.
    vars: &'f [VariantInfo],
    /// A `StructImpl` per variant.
    struct_impls: Vec<StructImpl<'f, 'f>>,
}

// Constructors
impl<'c, 'f> BranchImpl<'c, 'f> {
    /// Constructor for a BranchImpl.
    ///
    /// # Arguments
    /// - `complete`: Whether this parser must succeed in parsing all input or not.
    /// - `recursive`: Whether the main type does auxillary type erasure or not.
    /// - `attrs`: The set of [`OuterAttr`]ibutes to scan and decide if we need to build a
    ///   TermImpl.
    /// - `variants`: The set of [`VariantInfo`]s of the variants to generate for.
    #[inline]
    pub fn new(complete: Complete<'c>, recursive: bool, attrs: &'f [OuterAttr], variants: &'f [VariantInfo]) -> Result<Option<Self>, Error> {
        if OuterAttr::has_as(attrs).is_none() && OuterAttr::has_try_as(attrs).is_none() {
            let expects = OuterAttr::has_expects(attrs);
            Ok(Some(Self {
                complete,
                recursive,
                expects,
                vars: variants,
                struct_impls: variants
                    .into_iter()
                    // NOTE: The StructImpl itself musn't be recursive! Its types are just used as-is.
                    .map(|v| {
                        let whitespace = Whitespace(VariantAttr::has_whitespace(&v.attrs));
                        let complete = Complete(whitespace, VariantAttr::has_complete(&v.attrs));
                        StructImpl::new(complete, false, &v.attrs, v.struct_ty, &v.fields)
                    })
                    .collect::<Result<Vec<StructImpl<'f, 'f>>, Error>>()?,
            }))
        } else {
            Ok(None)
        }
    }
}

// Subdivisions - Types
impl<'c, 'f> BranchImpl<'c, 'f> {
    /// Generates the type of the formatter for this BranchImpl.
    #[inline(always)]
    pub fn fmt_ty(&self) -> FmtTyImpl<'f, '_, 'f> {
        FmtTyImpl(tys::BranchFmt(
            self.expects,
            self.vars.into_iter().zip(self.struct_impls.iter()).filter_map(|(i, s)| if !i.skip { Some(s) } else { None }).collect(),
        ))
    }

    /// The type of the error for this implementation.
    #[inline(always)]
    pub fn err_ty(&self) -> ErrTyImpl<'_, 'f> {
        ErrTyImpl(tys::BranchErr(
            self.recursive,
            self.vars.into_iter().zip(self.struct_impls.iter()).filter_map(|(i, s)| if !i.skip { Some(s) } else { None }).collect(),
        ))
    }
}

// Subdivisions - Impls
impl<'c, 'f> BranchImpl<'c, 'f> {
    /// Generates the `expects()`-impl for this BranchImpl.
    #[inline(always)]
    pub fn expects_impl(&self) -> ExpectsImpl<'f, '_, 'f> {
        ExpectsImpl(tys::BranchFmt(
            self.expects,
            self.vars.into_iter().zip(self.struct_impls.iter()).filter_map(|(i, s)| if !i.skip { Some(s) } else { None }).collect(),
        ))
    }

    /// Generates the `parse()`-impl for this BranchImpl.
    #[inline(always)]
    pub const fn parse_impl(&self) -> ParseImpl<'_, 'c, 'f> { ParseImpl(self) }
}

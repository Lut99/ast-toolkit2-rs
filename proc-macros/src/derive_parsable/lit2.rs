//  LITERAL v2.rs
//    by Lut99
//
//  Description:
//!   An improved version of `Parser` generation for literals.
//

use std::borrow::Cow;

use proc_macro2::{Span, TokenStream as TokenStream2};
use quote::{ToTokens, quote};
use syn::{Error, Expr, ExprLit, Ident, Lit, LitStr, Type};

use super::attrs::StructAttribute;
use super::aux::{ExtraPath, FieldInfo, StructTy};


/***** SUBDIVISIONS *****/
/// Generates the formatter type for [`LitImpl`].
pub struct FmtTyImpl;
impl ToTokens for FmtTyImpl {
    #[inline]
    fn to_tokens(&self, tokens: &mut TokenStream2) { tokens.extend(quote! { &'static ::std::primitive::str }); }
}

/// Generates the error type for [`LitImpl`].
pub struct ErrTyImpl<'f>(&'f Type);
impl<'f> ToTokens for ErrTyImpl<'f> {
    #[inline]
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        let ty = self.0;
        tokens.extend(quote! { ::ast_toolkit2::nibble::macros::ConvertError<<#ty as ::ast_toolkit2::nibble::convert::Convert>::Error> });
    }
}



/// Generates the formatter constructor for [`LitImpl`].
pub struct ExpectsImpl<'a>(&'a Expr);
impl<'a> ToTokens for ExpectsImpl<'a> {
    #[inline(always)]
    fn to_tokens(&self, tokens: &mut TokenStream2) { self.0.to_tokens(tokens) }
}

/// Generates the parser implementation for [`LitImpl`].
pub struct ParseImpl<'a, 'b, 'f>(Option<&'a Ident>, &'b LitImpl<'f>);
impl<'a, 'b, 'f> ToTokens for ParseImpl<'a, 'b, 'f> {
    #[inline(always)]
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        // Write the regex first
        let regex = self.1.regex;
        tokens.extend(quote! {
            static REGEX: ::std::sync::LazyLock<::ast_toolkit2::nibble::macros::Regex> = ::std::sync::LazyLock::new(|| ::std::result::Result::unwrap(::ast_toolkit2::nibble::macros::Regex::new(#regex)));
        });

        // Write the parse step
        let expects = self.1.expects.as_ref();
        tokens.extend(quote! {
            let ((value, loc), rem) = ::ast_toolkit2::nibble::error::ResultExt::map_nerr(
                ::ast_toolkit2::nibble::macros::parse::parse_lit_impl(#expects, &REGEX, rem),
                #[allow(unreachable_code)]
                |_| ::std::unreachable!(),
            )?;
        });

        // Write the conversion
        let ty = self.1.ty;
        tokens.extend(quote! {
            let value = ::std::result::Result::map_err(
                <#ty as ::ast_toolkit2::nibble::convert::Convert>::try_parse(value),
                |err| ::ast_toolkit2::nibble::error::NibbleError::Error(::ast_toolkit2::nibble::macros::ConvertError(err, loc))
            )?;
        });

        // Then write the appropriate `Self` builder
        let extra_path = ExtraPath(self.0);
        if let Some((value_field, loc_field)) = self.1.fields {
            tokens.extend(quote! {
                (Self #extra_path { #value_field: value, #loc_field: ::std::convert::From::from(loc) }, rem)
            });
        } else {
            tokens.extend(quote! {
                (Self #extra_path(value, ::std::convert::From::from(loc)), rem)
            });
        }
    }
}





/***** LIBRARY *****/
/// Helper struct for generating terminal parsers.
pub struct LitImpl<'f> {
    expects: Cow<'f, Expr>,
    regex:   &'f LitStr,
    ty:      &'f Type,
    fields:  Option<(&'f Ident, &'f Ident)>,
}

// Constructors
impl<'f> LitImpl<'f> {
    /// Constructor for a LitImpl.
    ///
    /// # Arguments
    /// - `attrs`: The set of [`OuterAttr`]ibutes to scan and decide if we need to build a
    ///   LitImpl.
    /// - `fields`: The set of [`Fields`] of the variant/struct to generate for.
    #[inline]
    pub fn new<A: StructAttribute>(attrs: &'f [A], struct_ty: StructTy, fields: &'f [FieldInfo]) -> Result<Option<Self>, Error> {
        if let Some(regex) = A::has_lit(attrs) {
            let expects = A::has_expects(attrs).map(Cow::Borrowed).unwrap_or_else(|| {
                Cow::Owned(Expr::Lit(ExprLit {
                    attrs: Vec::new(),
                    lit:   Lit::Str(LitStr::new(&format!("a literal matching the regex {:?}", regex.value()), regex.span())),
                }))
            });
            let fs = if fields.len() == 2 {
                if matches!(struct_ty, StructTy::Named) {
                    let mut iter = fields.iter();
                    Some((&iter.next().unwrap().name, &iter.next().unwrap().name))
                } else {
                    None
                }
            } else {
                return Err(Error::new(Span::call_site(), "A literal must have exactly two fields"));
            };
            let ty = &fields[0].ty;
            Ok(Some(Self { expects, regex, ty, fields: fs }))
        } else {
            Ok(None)
        }
    }
}

// Subdivisions - Types
impl<'f> LitImpl<'f> {
    /// Generates the type of the formatter for this LitImpl.
    #[inline(always)]
    pub const fn fmt_ty(&self) -> FmtTyImpl { FmtTyImpl }

    /// The type of the error for this implementation.
    #[inline(always)]
    pub const fn err_ty(&self) -> ErrTyImpl<'f> { ErrTyImpl(self.ty) }
}

// Subdivisions - Impls
impl<'f> LitImpl<'f> {
    /// Generates the `expects()`-impl for this LitImpl.
    #[inline(always)]
    pub fn expects_impl(&self) -> ExpectsImpl<'_> { ExpectsImpl(self.expects.as_ref()) }

    /// Generates the `parse()`-impl for this LitImpl.
    #[inline(always)]
    pub const fn parse_impl<'p>(&self, extra_path: Option<&'p Ident>) -> ParseImpl<'p, '_, 'f> { ParseImpl(extra_path, self) }
}

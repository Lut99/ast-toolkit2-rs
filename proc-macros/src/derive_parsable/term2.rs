//  TERMINAL v2.rs
//    by Lut99
//
//  Description:
//!   Implements the New:tm: And Improved:tm: logic for terminals, i.e., tag
//!   parsers.
//

use std::borrow::Cow;

use proc_macro2::{Span, TokenStream as TokenStream2};
use quote::{ToTokens, quote};
use syn::{Error, Ident, LitStr};

use super::attrs::StructAttribute;
use super::aux::{FieldInfo, StructTy};


/***** SUBDIVISIONS *****/
/// Generates the formatter type for [`TermImpl`].
pub struct FmtTyImpl;
impl ToTokens for FmtTyImpl {
    #[inline]
    fn to_tokens(&self, tokens: &mut TokenStream2) { tokens.extend(quote! { &'static ::std::primitive::str }); }
}

/// Generates the error type for [`TermImpl`].
pub struct ErrTyImpl;
impl ToTokens for ErrTyImpl {
    #[inline]
    fn to_tokens(&self, tokens: &mut TokenStream2) { tokens.extend(quote! { ::std::convert::Infallible }); }
}



/// Generates the formatter constructor for [`TermImpl`].
pub struct ExpectsImpl<'a>(&'a LitStr);
impl<'a> ToTokens for ExpectsImpl<'a> {
    #[inline(always)]
    fn to_tokens(&self, tokens: &mut TokenStream2) { self.0.to_tokens(tokens) }
}

/// Generates the parser implementation for [`TermImpl`].
pub struct ParseImpl<'a, 'f>(&'a TermImpl<'f>);
impl<'a, 'f> ToTokens for ParseImpl<'a, 'f> {
    #[inline(always)]
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        let expects = &self.0.expects;
        let term = &self.0.term;
        if let Some(sepcheck) = &self.0.sepcheck {
            // Keyword match
            // Write the regex first
            tokens.extend(quote! {
                static REGEX: ::std::sync::LazyLock<::ast_toolkit2::nibble::macros::Regex> = ::std::sync::LazyLock::new(|| ::std::result::Result::unwrap(::ast_toolkit2::nibble::macros::Regex::new(#sepcheck)));
            });

            // Write the parse step
            tokens.extend(quote! {
                let (loc, rem) = ::ast_toolkit2::nibble::macros::parse_term_kw_impl(#expects, #term, &REGEX, rem)?;
            });
        } else {
            // Write the parse step
            tokens.extend(quote! {
                let (loc, rem) = ::ast_toolkit2::nibble::macros::parse_term_punct_impl(#expects, #term, rem)?;
            });
        }

        // Write the correct constructor
        if let Some(field) = &self.0.only_field {
            tokens.extend(quote! {
                (Self { #field: ::std::convert::From::from(loc) }, rem)
            });
        } else {
            tokens.extend(quote! {
                (Self(::std::convert::From::from(loc)), rem)
            });
        }
    }
}





/***** LIBRARY *****/
/// Helper struct for generating terminal parsers.
pub struct TermImpl<'f> {
    expects: Cow<'f, LitStr>,
    term: &'f LitStr,
    sepcheck: Option<&'f LitStr>,
    only_field: Option<&'f Ident>,
}

// Constructors
impl<'f> TermImpl<'f> {
    /// Constructor for a TermImpl.
    ///
    /// # Arguments
    /// - `attrs`: The set of [`OuterAttr`]ibutes to scan and decide if we need to build a
    ///   TermImpl.
    /// - `fields`: The set of [`Fields`] of the variant/struct to generate for.
    #[inline]
    pub fn new<A: StructAttribute>(attrs: &'f [A], struct_ty: StructTy, fields: &'f [FieldInfo]) -> Result<Option<Self>, Error> {
        if let Some(term) = A::has_term(attrs) {
            let expects =
                A::has_expects(attrs).map(Cow::Borrowed).unwrap_or_else(|| Cow::Owned(LitStr::new(&format!("{:?}", term.value()), term.span())));
            let sepcheck = A::has_sep_check(attrs);
            let only_field = if fields.len() == 1 {
                if matches!(struct_ty, StructTy::Named) { Some(&fields.iter().next().unwrap().name) } else { None }
            } else {
                return Err(Error::new(Span::call_site(), "A terminal must have exactly one field"));
            };
            Ok(Some(Self { expects, term, sepcheck, only_field }))
        } else {
            Ok(None)
        }
    }
}

// Subdivisions - Types
impl<'f> TermImpl<'f> {
    /// Generates the type of the formatter for this TermImpl.
    #[inline(always)]
    pub const fn fmt_ty(&self) -> FmtTyImpl { FmtTyImpl }

    /// The type of the error for this implementation.
    #[inline(always)]
    pub const fn err_ty(&self) -> ErrTyImpl { ErrTyImpl }
}

// Subdivisions - Impls
impl<'f> TermImpl<'f> {
    /// Generates the `expects()`-impl for this TermImpl.
    #[inline(always)]
    pub fn expects_impl(&self) -> ExpectsImpl<'_> { ExpectsImpl(self.expects.as_ref()) }

    /// Generates the `parse()`-impl for this TermImpl.
    #[inline(always)]
    pub const fn parse_impl(&self) -> ParseImpl<'_, 'f> { ParseImpl(self) }
}

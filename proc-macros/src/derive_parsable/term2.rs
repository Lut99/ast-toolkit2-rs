//  TERMINAL v2.rs
//    by Lut99
//
//  Description:
//!   Implements the New:tm: And Improved:tm: logic for terminals, i.e., tag
//!   parsers.
//

use proc_macro2::{Span, TokenStream as TokenStream2};
use quote::{ToTokens, quote};
use syn::{Error, Expr, ExprLit, Ident, Lit, LitStr};

use super::Complete;
use super::attrs::StructAttribute;
use super::aux::{ExtraPath, FieldInfo, StructTy};


/***** HELPER FUNCTIONS *****/
/// Gets an expression as a string literal, if it is.
#[inline]
fn as_lit_str(expr: &Expr) -> Option<&LitStr> {
    match expr {
        Expr::Lit(ExprLit { lit: Lit::Str(s), attrs: _ }) => Some(s),
        _ => None,
    }
}





/***** SUBDIVISIONS *****/
/// Generates the formatter type for [`TermImpl`].
pub struct FmtTyImpl<'a>(&'a Expr);
impl<'a> ToTokens for FmtTyImpl<'a> {
    #[inline]
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        match as_lit_str(self.0) {
            Some(_) => tokens.extend(quote! { &'static ::std::primitive::str }),
            None => tokens.extend(quote! { ::ast_toolkit2::nibble::macros::TermFormatter }),
        }
    }
}

/// Generates the error type for [`TermImpl`].
pub struct ErrTyImpl;
impl ToTokens for ErrTyImpl {
    #[inline]
    fn to_tokens(&self, tokens: &mut TokenStream2) { tokens.extend(quote! { ::std::convert::Infallible }); }
}



/// Generates the formatter constructor for [`TermImpl`].
pub struct ExpectsImpl<'a>(&'a Expr);
impl<'a> ToTokens for ExpectsImpl<'a> {
    #[inline(always)]
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        let expr = self.0;
        match as_lit_str(expr) {
            Some(lit) => LitStr::new(&format!("{:?}", lit.value()), lit.span()).to_tokens(tokens),
            None => tokens.extend(quote! { ::ast_toolkit2::nibble::macros::TermFormatter(#expr) }),
        }
    }
}

/// Generates the parser implementation for [`TermImpl`].
pub struct ParseImpl<'a, 'b, 'c, 'f>(Option<&'a Ident>, &'b TermImpl<'c, 'f>);
impl<'a, 'b, 'c, 'f> ToTokens for ParseImpl<'a, 'b, 'c, 'f> {
    #[inline(always)]
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        let expects = &self.1.expects_impl();
        let term = &self.1.term;
        if let Some(closure) = &self.1.sepcheck {
            // Write the parse step
            tokens.extend(quote! {
                let (loc, rem) = ::ast_toolkit2::nibble::macros::parse::parse_term_kw_impl(#expects, #term, #closure, rem)?;
            });
        } else {
            // Write the parse step
            tokens.extend(quote! {
                let (loc, rem) = ::ast_toolkit2::nibble::macros::parse::parse_term_punct_impl(#expects, #term, rem)?;
            });
        }

        // Inject the completeness
        self.1.complete.to_tokens(tokens);

        // Write the correct constructor
        let extra_path = ExtraPath(self.0);
        if let Some(field) = &self.1.only_field {
            tokens.extend(quote! {
                (Self #extra_path { #field: ::std::convert::From::from(loc) }, rem)
            });
        } else {
            tokens.extend(quote! {
                (Self #extra_path(::std::convert::From::from(loc)), rem)
            });
        }
    }
}





/***** LIBRARY *****/
/// Helper struct for generating terminal parsers.
pub struct TermImpl<'c, 'f> {
    complete: Complete<'c>,
    expects: &'f Expr,
    term: &'f Expr,
    sepcheck: Option<&'f Expr>,
    only_field: Option<&'f Ident>,
}

// Constructors
impl<'c, 'f> TermImpl<'c, 'f> {
    /// Constructor for a TermImpl.
    ///
    /// # Arguments
    /// - `attrs`: The set of [`OuterAttr`]ibutes to scan and decide if we need to build a
    ///   TermImpl.
    /// - `fields`: The set of [`Fields`] of the variant/struct to generate for.
    #[inline]
    pub fn new<A: StructAttribute>(
        complete: Complete<'c>,
        attrs: &'f [A],
        struct_ty: StructTy,
        fields: &'f [FieldInfo],
    ) -> Result<Option<Self>, Error> {
        if let Some(term) = A::has_term(attrs) {
            let expects = A::has_expects(attrs).unwrap_or(term);
            let sepcheck = A::has_sep_check(attrs);
            let only_field = if fields.len() == 1 {
                if matches!(struct_ty, StructTy::Named) { Some(&fields.iter().next().unwrap().name) } else { None }
            } else {
                return Err(Error::new(Span::call_site(), "A terminal must have exactly one field"));
            };
            Ok(Some(Self { complete, expects, term, sepcheck, only_field }))
        } else {
            Ok(None)
        }
    }
}

// Subdivisions - Types
impl<'c, 'f> TermImpl<'c, 'f> {
    /// Generates the type of the formatter for this TermImpl.
    #[inline(always)]
    pub const fn fmt_ty(&self) -> FmtTyImpl<'_> { FmtTyImpl(self.expects) }

    /// The type of the error for this implementation.
    #[inline(always)]
    pub const fn err_ty(&self) -> ErrTyImpl { ErrTyImpl }
}

// Subdivisions - Impls
impl<'c, 'f> TermImpl<'c, 'f> {
    /// Generates the `expects()`-impl for this TermImpl.
    #[inline(always)]
    pub const fn expects_impl(&self) -> ExpectsImpl<'_> { ExpectsImpl(self.expects) }

    /// Generates the `parse()`-impl for this TermImpl.
    #[inline(always)]
    pub const fn parse_impl<'p>(&self, extra_path: Option<&'p Ident>) -> ParseImpl<'p, '_, 'c, 'f> { ParseImpl(extra_path, self) }
}

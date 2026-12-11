//  TYPES.rs
//    by Lut99
//
//  Description:
//!   Contains [`ToTokens]` generators for building formatter- and error type references.
//

use proc_macro2::{Span, TokenStream as TokenStream2};
use quote::{ToTokens, quote};
use syn::{Expr, Ident};

use super::super::struct2::StructImpl;
use super::FieldInfo;
use super::branch_finder::BranchFinder;
use super::tuple_splitter::TupleSplitter;


/***** HELPERS *****/
enum ExpectedTyOrTupleSplitter<'a, F, I: Iterator<Item = IT>, IT> {
    Expected,
    TupleSplitter(TupleSplitter<'a, F, I, IT>),
}
impl<'a, F: Fn(usize) -> FT, I: Clone + Iterator<Item = IT>, FT: ToTokens, IT: Clone + ToTokens> ToTokens
    for ExpectedTyOrTupleSplitter<'a, F, I, IT>
{
    #[inline]
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        match self {
            Self::Expected => tokens.extend(quote! { &'static ::std::primitive::str }),
            Self::TupleSplitter(ts) => ts.to_tokens(tokens),
        }
    }
}

enum ExpectedInstOrTupleSplitter<'a, F, I: Iterator<Item = IT>, IT> {
    Expected(&'a Expr),
    TupleSplitter(TupleSplitter<'a, F, I, IT>),
}
impl<'a, F: Fn(usize) -> FT, I: Clone + Iterator<Item = IT>, FT: ToTokens, IT: Clone + ToTokens> ToTokens
    for ExpectedInstOrTupleSplitter<'a, F, I, IT>
{
    #[inline]
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        match self {
            Self::Expected(expr) => expr.to_tokens(tokens),
            Self::TupleSplitter(ts) => ts.to_tokens(tokens),
        }
    }
}

enum RecursiveOrTupleSplitter<'a, F, I: Iterator<Item = IT>, IT> {
    Recursive,
    TupleSplitter(TupleSplitter<'a, F, I, IT>),
}
impl<'a, F: Fn(usize) -> FT, I: Clone + Iterator<Item = IT>, FT: ToTokens, IT: Clone + ToTokens> ToTokens for RecursiveOrTupleSplitter<'a, F, I, IT> {
    #[inline]
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        match self {
            Self::Recursive => tokens.extend(quote! { ::ast_toolkit2::nibble::macros::DynError<::std::primitive::u8> }),
            Self::TupleSplitter(ts) => ts.to_tokens(tokens),
        }
    }
}





/***** LIBRARY *****/
/// A helper type that allows one to correctly generate formatter references for sequences.
pub struct SeqFmt<'a, 'f>(pub Option<&'a Expr>, pub &'f [FieldInfo]);

// Subdivisions
impl<'a, 'f> SeqFmt<'a, 'f> {
    /// Returns something [`ToTokens`] that will generate a reference to the correct formatter,
    /// possible nesting them, for type reasons.
    #[inline(always)]
    pub fn ty(&self) -> impl ToTokens {
        if self.0.is_some() {
            ExpectedTyOrTupleSplitter::Expected
        } else {
            ExpectedTyOrTupleSplitter::TupleSplitter(TupleSplitter::chevrons(
                &|i| {
                    let ident = Ident::new(&format!("SeqFormatter{i}"), Span::call_site());
                    quote! { ::ast_toolkit2::nibble::macros::seqs::#ident }
                },
                self.1.into_iter().filter(|f| !f.skip).map(|f| {
                    let ty = f.parsed_ty();
                    quote! { <#ty as ::ast_toolkit2::nibble::Parsable<::std::primitive::u8>>::Formatter }
                }),
            ))
        }
    }

    /// Returns something [`ToTokens`] that will generate a reference to the correct formatter,
    /// possible nesting them, for instantiation reasons.
    #[inline(always)]
    pub fn constr(&self) -> impl ToTokens {
        if let Some(expected) = self.0 {
            ExpectedInstOrTupleSplitter::Expected(expected)
        } else {
            ExpectedInstOrTupleSplitter::TupleSplitter(TupleSplitter::parens(
                &|i| {
                    let ident = Ident::new(&format!("SeqFormatter{i}"), Span::call_site());
                    quote! { ::ast_toolkit2::nibble::macros::seqs::#ident }
                },
                self.1.into_iter().filter(|f| !f.skip).map(|f| {
                    let ty = f.parsed_ty();
                    quote! { <#ty as ::ast_toolkit2::nibble::Parsable<::std::primitive::u8>>::expects() }
                }),
            ))
        }
    }
}



/// A helper type that allows one to correctly generate formatter references for branches.
pub struct BranchFmt<'a, 'b, 'f>(pub Option<&'a Expr>, pub Vec<&'b StructImpl<'f>>);

// Subdivisions
impl<'a, 'b, 'f> BranchFmt<'a, 'b, 'f> {
    /// Returns something [`ToTokens`] that will generate a reference to the correct formatter,
    /// possible nesting them, for type reasons.
    #[inline(always)]
    pub fn ty(&self) -> impl ToTokens {
        if self.0.is_some() {
            ExpectedTyOrTupleSplitter::Expected
        } else {
            ExpectedTyOrTupleSplitter::TupleSplitter(TupleSplitter::chevrons(
                &|i| {
                    let ident = Ident::new(&format!("BranchFormatter{i}"), Span::call_site());
                    quote! { ::ast_toolkit2::nibble::macros::seqs::#ident }
                },
                self.1.iter().map(|s| s.fmt_ty()),
            ))
        }
    }

    /// Returns something [`ToTokens`] that will generate a reference to the correct formatter,
    /// possible nesting them, for instantiation reasons.
    #[inline(always)]
    pub fn constr(&self) -> impl ToTokens {
        if let Some(expected) = self.0 {
            ExpectedInstOrTupleSplitter::Expected(expected)
        } else {
            ExpectedInstOrTupleSplitter::TupleSplitter(TupleSplitter::parens(
                &|i| {
                    let ident = Ident::new(&format!("BranchFormatter{i}"), Span::call_site());
                    quote! { ::ast_toolkit2::nibble::macros::seqs::#ident }
                },
                self.1.iter().map(|f| f.expects_impl()),
            ))
        }
    }
}



/// A helper type that allows one to correctly generate error references.
pub struct SeqErr<'f>(pub bool, pub &'f [FieldInfo]);

// Subdivisions
impl<'f> SeqErr<'f> {
    /// Returns something [`ToTokens`] that will generate a reference to the correct tuple error,
    /// possible nesting them, for type reasons.
    ///
    /// # Arguments
    /// - `recursive`: Whether the parent is recursive and will, therefore, erase all types.
    #[inline(always)]
    pub fn ty(&self) -> impl ToTokens {
        if self.0 {
            // It's recursive
            RecursiveOrTupleSplitter::Recursive
        } else {
            RecursiveOrTupleSplitter::TupleSplitter(TupleSplitter::chevrons(
                &|i| {
                    let ident = Ident::new(&format!("Error{i}"), Span::call_site());
                    quote! { ::ast_toolkit2::nibble::macros::seqs::#ident }
                },
                self.1.into_iter().filter(|f| !f.skip).map(|f| {
                    let ty = f.parsed_ty();
                    let res = if f.try_as {
                        let og_ty = &f.ty;
                        quote! { ::ast_toolkit2::nibble::macros::TryAsError<<#ty as ::ast_toolkit2::nibble::Parsable<::std::primitive::u8>>::Error, <#og_ty as ::std::convert::TryFrom<#ty>>::Error> }
                    } else {
                        quote! { <#ty as ::ast_toolkit2::nibble::Parsable<::std::primitive::u8>>::Error }
                    };
                    if f.cut {
                        quote! { ::ast_toolkit2::nibble::macros::CutError<<#ty as ::ast_toolkit2::nibble::Parsable<::std::primitive::u8>>::Formatter, #res> }
                    } else {
                        res
                    }
                }),
            ))
        }
    }

    /// Returns something [`ToTokens`] that will generate a reference to the correct tuple error,
    /// possible nesting them, for construction reasons.
    ///
    /// # Arguments
    /// - `err`: The identifier of the error to put in the variable.
    /// - `try_as_error`: Whether or not this failed on conversion (true) or on parsing (false).
    /// - `cut_error`: Whether or not this field is failing while cutting errors.
    /// - `nth`: The index of the failed parser in the total sequence of parsers. Note that this
    ///   already skips over skipped variants!
    #[inline(always)]
    pub fn constr<'i>(&self, err: &'i Ident, try_as_error: bool, cut_error: bool, nth: usize) -> impl 'i + ToTokens
    where
        'f: 'i,
    {
        // Prepare the inner part to generate
        let info = self.1.into_iter().filter(|f| !f.skip).nth(nth).unwrap();
        let inner = if info.try_as {
            if try_as_error {
                quote! { ::ast_toolkit2::nibble::macros::TryAsError::Parse(#err) }
            } else {
                quote! { ::ast_toolkit2::nibble::macros::TryAsError::TryAs(#err) }
            }
        } else {
            err.to_token_stream()
        };
        let inner = if info.cut {
            if cut_error {
                quote! { ::ast_toolkit2::nibble::macros::CutError(#inner) }
            } else {
                quote! { ::ast_toolkit2::nibble::macros::CutError(::ast_toolkit2::nibble::error::NibbleError::Error(#inner)) }
            }
        } else {
            inner
        };

        // Generate the normal code
        let res = BranchFinder::new(
            nth + 1,
            self.1.into_iter().filter(|f| !f.skip).count(),
            |i| {
                let ident = Ident::new(&format!("Error{i}"), Span::call_site());
                quote! { ::ast_toolkit2::nibble::macros::seqs::#ident }
            },
            |i| Ident::new(&format!("Parser{i}"), Span::call_site()),
            inner,
        )
        .into_token_stream();

        // Wrap it in the type-erasing error type if necessary
        if self.0 {
            quote! { ::ast_toolkit2::nibble::macros::DynError::new(::std::boxed::Box::new(#res)) }
        } else {
            res
        }
    }
}



/// A helper type that allows one to correctly generate error references.
pub struct BranchErr<'a, 'f>(pub bool, pub Vec<&'a StructImpl<'f>>);

// Subdivisions
impl<'a, 'f> BranchErr<'a, 'f> {
    /// Returns something [`ToTokens`] that will generate a reference to the correct tuple error,
    /// possible nesting them, for type reasons.
    #[inline(always)]
    pub fn ty(&self) -> impl ToTokens {
        if self.0 {
            // It's recursive
            RecursiveOrTupleSplitter::Recursive
        } else {
            RecursiveOrTupleSplitter::TupleSplitter(TupleSplitter::chevrons(
                &|i| {
                    let ident = Ident::new(&format!("Error{i}"), Span::call_site());
                    quote! { ::ast_toolkit2::nibble::macros::seqs::#ident }
                },
                self.1.iter().map(|s| s.err_ty()),
            ))
        }
    }

    /// Returns something [`ToTokens`] that will generate a reference to the correct tuple error,
    /// possible nesting them, for construction reasons.
    ///
    /// # Arguments
    /// - `err`: The identifier of the error to put in the variable.
    /// - `nth`: The index of the failed parser in the total sequence of parsers.
    #[inline(always)]
    pub fn constr<'i>(&self, err: &'i Ident, nth: usize) -> impl 'i + ToTokens
    where
        'f: 'i,
    {
        // Generate the normal code
        let res = BranchFinder::new(
            nth + 1,
            self.1.len(),
            |i| {
                let ident = Ident::new(&format!("Error{i}"), Span::call_site());
                quote! { ::ast_toolkit2::nibble::macros::seqs::#ident }
            },
            |i| Ident::new(&format!("Parser{i}"), Span::call_site()),
            err,
        )
        .into_token_stream();

        // Wrap it in the type-erasing error type if necessary
        if self.0 {
            quote! { ::ast_toolkit2::nibble::macros::DynError::new(::std::boxed::Box::new(#res)) }
        } else {
            res
        }
    }
}





/***** TESTS *****/
#[cfg(test)]
mod tests {
    use syn::punctuated::Punctuated;
    use syn::{Path, PathArguments, PathSegment, Type, TypePath};

    use super::*;

    #[test]
    fn test_err_ty() {
        let fields = (0..64)
            .into_iter()
            .map(|i| FieldInfo {
                name:   Ident::new(&format!("field{i}"), Span::call_site()),
                ty:     Type::Path(TypePath {
                    attrs: Vec::new(),
                    qself: None,
                    path:  Path {
                        leading_colon: None,
                        segments:      {
                            let mut segs = Punctuated::new();
                            segs.push(PathSegment { ident: Ident::new(&format!("u{i}"), Span::call_site()), arguments: PathArguments::None });
                            segs
                        },
                    },
                }),
                as_ty:  None,
                try_as: false,
                cut:    false,
                skip:   false,
            })
            .collect::<Vec<FieldInfo>>();

        // TODO make this nicer than a string comp one day
        assert_eq!(
            SeqErr(false, &fields).ty().into_token_stream().to_string(),
            ":: ast_toolkit2 :: nibble :: macros :: seqs :: Error16 < < u0 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> \
             :: Error , < u1 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u2 as :: ast_toolkit2 :: nibble \
             :: Parsable < :: std :: primitive :: u8 >> :: Error , < u3 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: \
             Error , < u4 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u5 as :: ast_toolkit2 :: nibble :: \
             Parsable < :: std :: primitive :: u8 >> :: Error , < u6 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: \
             Error , < u7 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u8 as :: ast_toolkit2 :: nibble :: \
             Parsable < :: std :: primitive :: u8 >> :: Error , < u9 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: \
             Error , < u10 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u11 as :: ast_toolkit2 :: nibble :: \
             Parsable < :: std :: primitive :: u8 >> :: Error , < u12 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: \
             Error , < u13 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u14 as :: ast_toolkit2 :: nibble :: \
             Parsable < :: std :: primitive :: u8 >> :: Error , :: ast_toolkit2 :: nibble :: macros :: seqs :: Error16 < < u15 as :: ast_toolkit2 \
             :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u16 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive \
             :: u8 >> :: Error , < u17 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u18 as :: ast_toolkit2 \
             :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u19 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive \
             :: u8 >> :: Error , < u20 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u21 as :: ast_toolkit2 \
             :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u22 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive \
             :: u8 >> :: Error , < u23 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u24 as :: ast_toolkit2 \
             :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u25 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive \
             :: u8 >> :: Error , < u26 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u27 as :: ast_toolkit2 \
             :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u28 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive \
             :: u8 >> :: Error , < u29 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , :: ast_toolkit2 :: nibble \
             :: macros :: seqs :: Error16 < < u30 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u31 as :: \
             ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u32 as :: ast_toolkit2 :: nibble :: Parsable < :: std \
             :: primitive :: u8 >> :: Error , < u33 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u34 as :: \
             ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u35 as :: ast_toolkit2 :: nibble :: Parsable < :: std \
             :: primitive :: u8 >> :: Error , < u36 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u37 as :: \
             ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u38 as :: ast_toolkit2 :: nibble :: Parsable < :: std \
             :: primitive :: u8 >> :: Error , < u39 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u40 as :: \
             ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u41 as :: ast_toolkit2 :: nibble :: Parsable < :: std \
             :: primitive :: u8 >> :: Error , < u42 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u43 as :: \
             ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u44 as :: ast_toolkit2 :: nibble :: Parsable < :: std \
             :: primitive :: u8 >> :: Error , :: ast_toolkit2 :: nibble :: macros :: seqs :: Error16 < < u45 as :: ast_toolkit2 :: nibble :: \
             Parsable < :: std :: primitive :: u8 >> :: Error , < u46 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: \
             Error , < u47 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u48 as :: ast_toolkit2 :: nibble :: \
             Parsable < :: std :: primitive :: u8 >> :: Error , < u49 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: \
             Error , < u50 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u51 as :: ast_toolkit2 :: nibble :: \
             Parsable < :: std :: primitive :: u8 >> :: Error , < u52 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: \
             Error , < u53 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u54 as :: ast_toolkit2 :: nibble :: \
             Parsable < :: std :: primitive :: u8 >> :: Error , < u55 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: \
             Error , < u56 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u57 as :: ast_toolkit2 :: nibble :: \
             Parsable < :: std :: primitive :: u8 >> :: Error , < u58 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: \
             Error , < u59 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , :: ast_toolkit2 :: nibble :: macros \
             :: seqs :: Error4 < < u60 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u61 as :: ast_toolkit2 \
             :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u62 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive \
             :: u8 >> :: Error , < u63 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error > > > > >"
        );
        assert_eq!(
            SeqErr(false, &fields).constr(&Ident::new("err", Span::call_site()), false, false, 16).into_token_stream().to_string(),
            ":: ast_toolkit2 :: nibble :: macros :: seqs :: Error16 :: Parser16 (:: ast_toolkit2 :: nibble :: macros :: seqs :: Error16 :: Parser2 \
             (err))"
        );
        assert_eq!(
            SeqErr(false, &fields).constr(&Ident::new("err", Span::call_site()), false, false, 33).into_token_stream().to_string(),
            ":: ast_toolkit2 :: nibble :: macros :: seqs :: Error16 :: Parser16 (:: ast_toolkit2 :: nibble :: macros :: seqs :: Error16 :: Parser16 \
             (:: ast_toolkit2 :: nibble :: macros :: seqs :: Error16 :: Parser4 (err)))"
        );



        let fields = (0..31)
            .into_iter()
            .map(|i| FieldInfo {
                name:   Ident::new(&format!("field{i}"), Span::call_site()),
                ty:     Type::Path(TypePath {
                    attrs: Vec::new(),
                    qself: None,
                    path:  Path {
                        leading_colon: None,
                        segments:      {
                            let mut segs = Punctuated::new();
                            segs.push(PathSegment { ident: Ident::new(&format!("u{i}"), Span::call_site()), arguments: PathArguments::None });
                            segs
                        },
                    },
                }),
                as_ty:  None,
                try_as: false,
                cut:    false,
                skip:   false,
            })
            .collect::<Vec<FieldInfo>>();

        assert_eq!(
            SeqErr(false, &fields).ty().into_token_stream().to_string(),
            ":: ast_toolkit2 :: nibble :: macros :: seqs :: Error16 < < u0 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> \
             :: Error , < u1 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u2 as :: ast_toolkit2 :: nibble \
             :: Parsable < :: std :: primitive :: u8 >> :: Error , < u3 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: \
             Error , < u4 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u5 as :: ast_toolkit2 :: nibble :: \
             Parsable < :: std :: primitive :: u8 >> :: Error , < u6 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: \
             Error , < u7 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u8 as :: ast_toolkit2 :: nibble :: \
             Parsable < :: std :: primitive :: u8 >> :: Error , < u9 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: \
             Error , < u10 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u11 as :: ast_toolkit2 :: nibble :: \
             Parsable < :: std :: primitive :: u8 >> :: Error , < u12 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: \
             Error , < u13 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u14 as :: ast_toolkit2 :: nibble :: \
             Parsable < :: std :: primitive :: u8 >> :: Error , :: ast_toolkit2 :: nibble :: macros :: seqs :: Error16 < < u15 as :: ast_toolkit2 \
             :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u16 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive \
             :: u8 >> :: Error , < u17 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u18 as :: ast_toolkit2 \
             :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u19 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive \
             :: u8 >> :: Error , < u20 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u21 as :: ast_toolkit2 \
             :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u22 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive \
             :: u8 >> :: Error , < u23 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u24 as :: ast_toolkit2 \
             :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u25 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive \
             :: u8 >> :: Error , < u26 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u27 as :: ast_toolkit2 \
             :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u28 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive \
             :: u8 >> :: Error , < u29 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u30 as :: ast_toolkit2 \
             :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error > >"
        );
        assert_eq!(
            SeqErr(false, &fields).constr(&Ident::new("err", Span::call_site()), false, false, 30).into_token_stream().to_string(),
            ":: ast_toolkit2 :: nibble :: macros :: seqs :: Error16 :: Parser16 (:: ast_toolkit2 :: nibble :: macros :: seqs :: Error16 :: Parser16 \
             (err))"
        );
    }
}

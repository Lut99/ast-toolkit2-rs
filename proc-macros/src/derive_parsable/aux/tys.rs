//  TYPES.rs
//    by Lut99
//
//  Description:
//!   Contains [`ToTokens]` generators for building formatter- and error type references.
//

use std::fmt::Display;

use proc_macro2::{Punct, Spacing, Span, TokenStream as TokenStream2};
use quote::{ToTokens, quote};
use syn::Ident;

use super::super::struct2::StructImpl;
use super::FieldInfo;


/***** HELPERS *****/
trait Skippable {
    fn skip(&self) -> bool;
}
impl<'a, 'f> Skippable for &'a StructImpl<'f> {
    #[inline(always)]
    fn skip(&self) -> bool { false }
}
impl Skippable for FieldInfo {
    #[inline(always)]
    fn skip(&self) -> bool { self.skip }
}



enum RecursiveOrGenerator<'a, F> {
    Recursive(bool),
    Generator(Generator<'a, F>),
}
impl<'a, F: Skippable> ToTokens for RecursiveOrGenerator<'a, F> {
    #[inline]
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        match self {
            Self::Recursive(false) => tokens.extend(quote! { ::std::boxed::Box<dyn ::std::fmt::Display> }),
            Self::Recursive(true) => tokens.extend(quote! { ::ast_toolkit2::nibble::macros::DynError<::std::primitive::u8> }),
            Self::Generator(g) => g.to_tokens(tokens),
        }
    }
}



#[derive(Clone, Copy)]
enum GeneratorTy {
    SeqFmt,
    BranchFmt,
    Error,
}
impl GeneratorTy {
    #[inline(always)]
    const fn is_err(&self) -> bool { matches!(self, Self::Error) }
}
impl Display for GeneratorTy {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SeqFmt => write!(f, "SeqFormatter"),
            Self::BranchFmt => write!(f, "BranchFormatter"),
            Self::Error => write!(f, "Error"),
        }
    }
}



struct Generator<'a, F> {
    recursive: bool,
    fields: &'a [F],
    elem_fn: for<'b> fn(&'b F, &'b mut TokenStream2),
    ty: GeneratorTy,
    use_parens_instead_of_chevrons: bool,
}
impl<'a, F: Skippable> ToTokens for Generator<'a, F> {
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        // If there's precisely one left, use it directly
        let mut iter = self.fields.into_iter().filter(|f| !f.skip());
        if let Some(only) = iter.next()
            && iter.next().is_none()
        {
            let mut res = TokenStream2::new();
            (self.elem_fn)(only, &mut res);
            if self.recursive && !self.ty.is_err() {
                tokens.extend(quote! { ::std::boxed::Box::new(#res) as ::std::boxed::Box<dyn ::std::fmt::Display> });
            } else if self.recursive {
                tokens.extend(quote! { ::ast_toolkit2::nibble::macros::DynError::new(#res) });
            } else {
                tokens.extend(res);
            }
            return;
        }

        // First write the first fifteen parameters, those which we can always write
        let mut total: usize = 0;
        let mut res = TokenStream2::new();
        let mut iter = self.fields.into_iter().enumerate().filter(|(_, f)| !f.skip()).peekable();
        for (_, field) in (&mut iter).take(15) {
            // Write a separating comma if we need to
            if total > 0 {
                res.extend([Punct::new(',', Spacing::Alone)]);
            }

            // Write the field's type
            (self.elem_fn)(field, &mut res);
            total += 1;
        }

        // Check if the iterator would want to write at least _two_ more
        if let Some((i, sixteenth)) = iter.next() {
            res.extend([Punct::new(',', Spacing::Alone)]);
            if iter.peek().is_some() {
                // There's two more. Recurse instead of writing the sixteenth
                Generator {
                    recursive: self.recursive,
                    fields: &self.fields[i..],
                    elem_fn: self.elem_fn,
                    ty: self.ty,
                    use_parens_instead_of_chevrons: self.use_parens_instead_of_chevrons,
                }
                .to_tokens(&mut res);
            } else {
                // There's only one. Write the sixteenth element
                (self.elem_fn)(sixteenth, &mut res);
            }
            total += 1;
        };

        // Now write the total picture
        let name = format!("{}{}", self.ty, total);
        let name = Ident::new(&name, Span::call_site());
        if self.use_parens_instead_of_chevrons {
            if self.recursive && !self.ty.is_err() {
                tokens.extend(
                    quote! { ::std::boxed::Box::new(::ast_toolkit2::nibble::macros::seqs::#name(#res)) as ::std::boxed::Box<dyn ::std::fmt::Display> },
                );
            } else if self.recursive {
                tokens.extend(quote! { ::ast_toolkit2::nibble::macros::DynError::new(::ast_toolkit2::nibble::macros::seqs::#name(#res)) });
            } else {
                tokens.extend(quote! { ::ast_toolkit2::nibble::macros::seqs::#name(#res) });
            }
        } else {
            #[cfg(debug_assertions)]
            assert!(!self.recursive);
            tokens.extend(quote! { ::ast_toolkit2::nibble::macros::seqs::#name<#res> });
        }
    }
}





/***** LIBRARY *****/
/// A helper type that allows one to correctly generate formatter references for sequences.
pub struct SeqFmt<'f>(pub bool, pub &'f [FieldInfo]);

// Subdivisions
impl<'f> SeqFmt<'f> {
    /// Returns something [`ToTokens`] that will generate a reference to the correct formatter,
    /// possible nesting them, for type reasons.
    #[inline(always)]
    pub fn ty(&self) -> impl ToTokens {
        if self.0 {
            RecursiveOrGenerator::Recursive(false)
        } else {
            RecursiveOrGenerator::Generator(Generator {
                recursive: false,
                fields: self.1,
                elem_fn: |field, tokens| {
                    let ty = field.parsed_ty();
                    tokens.extend(quote! { <#ty as ::ast_toolkit2::nibble::Parsable<::std::primitive::u8>>::Formatter });
                },
                ty: GeneratorTy::SeqFmt,
                use_parens_instead_of_chevrons: false,
            })
        }
    }

    /// Returns something [`ToTokens`] that will generate a reference to the correct formatter,
    /// possible nesting them, for instantiation reasons.
    #[inline(always)]
    pub fn constr(&self) -> impl ToTokens {
        Generator {
            recursive: self.0,
            fields: self.1,
            elem_fn: |field, tokens| {
                let ty = field.parsed_ty();
                tokens.extend(quote! { <#ty as ::ast_toolkit2::nibble::Parsable<::std::primitive::u8>>::expects() });
            },
            ty: GeneratorTy::SeqFmt,
            use_parens_instead_of_chevrons: true,
        }
    }
}



/// A helper type that allows one to correctly generate formatter references for branches.
pub struct BranchFmt<'a, 'f>(pub bool, pub Vec<&'a StructImpl<'f>>);

// Subdivisions
impl<'a, 'f> BranchFmt<'a, 'f> {
    /// Returns something [`ToTokens`] that will generate a reference to the correct formatter,
    /// possible nesting them, for type reasons.
    #[inline(always)]
    pub fn ty(&self) -> impl ToTokens {
        if self.0 {
            RecursiveOrGenerator::Recursive(false)
        } else {
            RecursiveOrGenerator::Generator(Generator {
                recursive: false,
                fields: &self.1,
                elem_fn: |struct_impl, tokens| {
                    struct_impl.fmt_ty().to_tokens(tokens);
                },
                ty: GeneratorTy::BranchFmt,
                use_parens_instead_of_chevrons: false,
            })
        }
    }

    /// Returns something [`ToTokens`] that will generate a reference to the correct formatter,
    /// possible nesting them, for instantiation reasons.
    #[inline(always)]
    pub fn constr(&self) -> impl ToTokens {
        Generator {
            recursive: self.0,
            fields: &self.1,
            elem_fn: |struct_impl, tokens| {
                struct_impl.expects_impl().to_tokens(tokens);
            },
            ty: GeneratorTy::BranchFmt,
            use_parens_instead_of_chevrons: true,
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
            RecursiveOrGenerator::Recursive(true)
        } else {
            RecursiveOrGenerator::Generator(Generator {
                recursive: false,
                fields: self.1,
                elem_fn: |field, tokens| {
                    let ty = field.parsed_ty();
                    let res = if field.try_as {
                        let og_ty = &field.ty;
                        quote! { ::ast_toolkit2::nibble::macros::TryAsError<<#ty as ::ast_toolkit2::nibble::Parsable<::std::primitive::u8>>::Error, <#og_ty as ::std::convert::TryFrom<#ty>>::Error> }
                    } else {
                        quote! { <#ty as ::ast_toolkit2::nibble::Parsable<::std::primitive::u8>>::Error }
                    };
                    if field.cut {
                        tokens.extend(quote! { ::ast_toolkit2::nibble::macros::CutError<<#ty as ::ast_toolkit2::nibble::Parsable<::std::primitive::u8>>::Formatter, #res> });
                    } else {
                        tokens.extend(res);
                    }
                },
                ty: GeneratorTy::Error,
                use_parens_instead_of_chevrons: false,
            })
        }
    }

    /// Returns something [`ToTokens`] that will generate a reference to the correct tuple error,
    /// possible nesting them, for construction reasons.
    ///
    /// # Arguments
    /// - `err`: The identifier of the error to put in the variable.
    /// - `try_as_error`: Whether or not this failed on conversion (true) or on parsing (false).
    /// - `cut_error`: Whether or not this field is failing while cutting errors.
    /// - `nth`: The index of the failed parser in the total sequence of parsers.
    #[inline(always)]
    pub fn constr<'i>(&self, err: &'i Ident, try_as_error: bool, cut_error: bool, nth: usize) -> impl 'i + ToTokens
    where
        'f: 'i,
    {
        struct Generator<'i>(bool, &'i Ident, &'i FieldInfo, bool, bool, usize, usize);
        impl<'i> ToTokens for Generator<'i> {
            fn to_tokens(&self, tokens: &mut TokenStream2) {
                let Self(recursive, ident, info, try_as_error, cut_as_error, i, total) = self;

                // Don't bother if there's only 1 left
                if *total == 1 {
                    let res = if info.try_as {
                        if *try_as_error {
                            quote! { ::ast_toolkit2::nibble::macros::TryAsError::Parse(#ident) }
                        } else {
                            quote! { ::ast_toolkit2::nibble::macros::TryAsError::TryAs(#ident) }
                        }
                    } else {
                        quote! { #ident }
                    };
                    if *recursive {
                        tokens.extend(quote! { ::ast_toolkit2::nibble::macros::DynError::new(#res) });
                    } else {
                        tokens.extend(res);
                    }
                    return;
                }

                // Do we write the inner or outer type?
                if *total <= 16 || *i < 15 {
                    let err = Ident::new(&format!("Error{}", (*total).min(16)), Span::call_site());
                    let var = Ident::new(&format!("Parser{}", i % 16 + 1), Span::call_site());
                    let inner = if info.try_as {
                        if *try_as_error {
                            quote! { ::ast_toolkit2::nibble::macros::TryAsError::Parse(#ident) }
                        } else {
                            quote! { ::ast_toolkit2::nibble::macros::TryAsError::TryAs(#ident) }
                        }
                    } else {
                        ident.to_token_stream()
                    };
                    let res = if info.cut {
                        if *cut_as_error {
                            quote! { ::ast_toolkit2::nibble::macros::seqs::#err::#var(::ast_toolkit2::nibble::macros::CutError(#inner)) }
                        } else {
                            quote! { ::ast_toolkit2::nibble::macros::seqs::#err::#var(::ast_toolkit2::nibble::macros::CutError(::ast_toolkit2::nibble::error::NibbleError::Error(#inner))) }
                        }
                    } else {
                        quote! { ::ast_toolkit2::nibble::macros::seqs::#err::#var(#inner) }
                    };
                    if *recursive {
                        tokens.extend(quote! { ::ast_toolkit2::nibble::macros::DynError::new(#res) });
                    } else {
                        tokens.extend(res);
                    }
                } else {
                    let res = Self(*recursive, ident, info, *try_as_error, *cut_as_error, *i - 15, *total - 15).into_token_stream();
                    tokens.extend(quote! { ::ast_toolkit2::nibble::macros::seqs::Error16::Parser16(#res) });
                }
            }
        }

        Generator(self.0, err, &self.1[nth], try_as_error, cut_error, nth, self.1.into_iter().filter(|f| !f.skip).count())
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
            RecursiveOrGenerator::Recursive(true)
        } else {
            RecursiveOrGenerator::Generator(Generator {
                recursive: false,
                fields: &self.1,
                elem_fn: |struct_impl, tokens| struct_impl.err_ty().to_tokens(tokens),
                ty: GeneratorTy::Error,
                use_parens_instead_of_chevrons: false,
            })
        }
    }

    /// Returns something [`ToTokens`] that will generate a reference to the correct tuple error,
    /// possible nesting them, for construction reasons.
    ///
    /// # Arguments
    /// - `err`: The identifier of the error to put in the variable.
    /// - `try_as_error`: Whether or not this failed on conversion (true) or on parsing (false).
    /// - `nth`: The index of the failed parser in the total sequence of parsers.
    #[inline(always)]
    pub fn constr<'i>(&self, err: &'i Ident, try_as_error: bool, nth: usize) -> impl 'i + ToTokens
    where
        'f: 'i,
    {
        struct Generator<'i>(bool, &'i Ident, bool, usize, usize);
        impl<'i> ToTokens for Generator<'i> {
            fn to_tokens(&self, tokens: &mut TokenStream2) {
                let Self(recursive, ident, try_as_error, i, total) = self;

                // Don't bother if there's only 1 left
                if *total == 1 {
                    if *recursive {
                        tokens.extend(quote! { ::ast_toolkit2::nibble::macros::DynError::new(#ident) });
                    } else {
                        tokens.extend(quote! { #ident });
                    }
                    return;
                }

                // Do we write the inner or outer type?
                if *total <= 16 || *i < 15 {
                    let err = Ident::new(&format!("Error{}", (*total).min(16)), Span::call_site());
                    let var = Ident::new(&format!("Parser{}", i % 16 + 1), Span::call_site());
                    if *recursive {
                        tokens.extend(quote! { ::ast_toolkit2::nibble::macros::DynError::new(::ast_toolkit2::nibble::macros::#err::#var(#ident)) });
                    } else {
                        tokens.extend(quote! { ::ast_toolkit2::nibble::macros::seqs::#err::#var(#ident) });
                    }
                } else {
                    let res = Self(*recursive, ident, *try_as_error, *i - 15, *total - 15).into_token_stream();
                    tokens.extend(quote! { ::ast_toolkit2::nibble::macros::seqs::Error16::Parser16(#res) });
                }
            }
        }

        Generator(self.0, err, try_as_error, nth, self.1.len())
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

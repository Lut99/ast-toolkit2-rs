//  TYPES.rs
//    by Lut99
//
//  Description:
//!   Contains [`ToTokens]` generators for building formatter- and error type references.
//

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



struct Generator<'a, F> {
    fields: &'a [F],
    elem_fn: for<'b> fn(&'b F, &'b mut TokenStream2),
    name_fn: fn(usize) -> String,
    use_parens_instead_of_chevrons: bool,
}
impl<'a, F: Skippable> ToTokens for Generator<'a, F> {
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        // If there's precisely one left, use it directly
        let mut iter = self.fields.into_iter().filter(|f| !f.skip());
        if let Some(only) = iter.next()
            && iter.next().is_none()
        {
            (self.elem_fn)(only, tokens);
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
                    fields: &self.fields[i..],
                    elem_fn: self.elem_fn,
                    name_fn: self.name_fn,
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
        let name = (self.name_fn)(total);
        let name = Ident::new(&name, Span::call_site());
        if self.use_parens_instead_of_chevrons {
            tokens.extend(quote! { ::ast_toolkit2::nibble::macros::#name(#res) });
        } else {
            tokens.extend(quote! { ::ast_toolkit2::nibble::macros::#name<#res> });
        }
    }
}





/***** LIBRARY *****/
/// A helper type that allows one to correctly generate formatter references for sequences.
pub struct SeqFmt<'f>(pub &'f [FieldInfo]);

// Subdivisions
impl<'f> SeqFmt<'f> {
    /// Returns something [`ToTokens`] that will generate a reference to the correct formatter,
    /// possible nesting them, for type reasons.
    #[inline(always)]
    pub fn ty(&self) -> impl ToTokens {
        Generator {
            fields: self.0,
            elem_fn: |field, tokens| {
                let ty = field.parsed_ty();
                tokens.extend(quote! { <#ty as ::ast_toolkit2::nibble::Parsable<::std::primitive::u8>>::Formatter });
            },
            name_fn: |i| format!("SeqFormatter{i}"),
            use_parens_instead_of_chevrons: false,
        }
    }

    /// Returns something [`ToTokens`] that will generate a reference to the correct formatter,
    /// possible nesting them, for instantiation reasons.
    #[inline(always)]
    pub fn constr(&self) -> impl ToTokens {
        Generator {
            fields: self.0,
            elem_fn: |field, tokens| {
                let ty = field.parsed_ty();
                tokens.extend(quote! { <#ty as ::ast_toolkit2::nibble::Parsable<::std::primitive::u8>>::expects() });
            },
            name_fn: |i| format!("SeqFormatter{i}"),
            use_parens_instead_of_chevrons: true,
        }
    }
}



/// A helper type that allows one to correctly generate formatter references for branches.
pub struct BranchFmt<'a, 'f>(pub Vec<&'a StructImpl<'f>>);

// Subdivisions
impl<'a, 'f> BranchFmt<'a, 'f> {
    /// Returns something [`ToTokens`] that will generate a reference to the correct formatter,
    /// possible nesting them, for type reasons.
    #[inline(always)]
    pub fn ty(&self) -> impl ToTokens {
        Generator {
            fields: &self.0,
            elem_fn: |struct_impl, tokens| {
                struct_impl.fmt_ty().to_tokens(tokens);
            },
            name_fn: |i| format!("BranchFormatter{i}"),
            use_parens_instead_of_chevrons: false,
        }
    }

    /// Returns something [`ToTokens`] that will generate a reference to the correct formatter,
    /// possible nesting them, for instantiation reasons.
    #[inline(always)]
    pub fn constr(&self) -> impl ToTokens {
        Generator {
            fields: &self.0,
            elem_fn: |struct_impl, tokens| {
                struct_impl.expects_impl().to_tokens(tokens);
            },
            name_fn: |i| format!("BranchFormatter{i}"),
            use_parens_instead_of_chevrons: true,
        }
    }
}



/// A helper type that allows one to correctly generate error references.
pub struct SeqErr<'f>(pub &'f [FieldInfo]);

// Subdivisions
impl<'f> SeqErr<'f> {
    /// Returns something [`ToTokens`] that will generate a reference to the correct tuple error,
    /// possible nesting them, for type reasons.
    #[inline(always)]
    pub fn ty(&self) -> impl ToTokens {
        Generator {
            fields: self.0,
            elem_fn: |field, tokens| {
                let ty = field.parsed_ty();
                if field.try_as {
                    let og_ty = &field.ty;
                    tokens.extend(quote! { ::ast_toolkit2::nibble::macros::TryAsError<<#ty as ::ast_toolkit2::nibble::Parsable<::std::primitive::u8>>::Error, <#og_ty as ::std::convert::TryFrom<#ty>>::Error> });
                } else {
                    tokens.extend(quote! { <#ty as ::ast_toolkit2::nibble::Parsable<::std::primitive::u8>>::Error });
                }
            },
            name_fn: |i| format!("Error{i}"),
            use_parens_instead_of_chevrons: false,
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
        struct Generator<'i>(&'i Ident, &'i FieldInfo, bool, usize, usize);
        impl<'i> ToTokens for Generator<'i> {
            fn to_tokens(&self, tokens: &mut TokenStream2) {
                let Self(ident, info, try_as_error, i, total) = self;

                // Don't bother if there's only 1 left
                if *total == 1 {
                    if info.try_as {
                        if *try_as_error {
                            tokens.extend(quote! { ::ast_toolkit2::nibble::macros::TryAsError::Parse(#ident) });
                        } else {
                            tokens.extend(quote! { ::ast_toolkit2::nibble::macros::TryAsError::TryAs(#ident) });
                        }
                    } else {
                        tokens.extend(quote! { #ident });
                    }
                    return;
                }

                // Do we write the inner or outer type?
                if *total <= 16 || *i < 15 {
                    let err = Ident::new(&format!("Error{}", (*total).min(16)), Span::call_site());
                    let var = Ident::new(&format!("Parser{}", i % 16 + 1), Span::call_site());
                    if info.try_as {
                        if *try_as_error {
                            tokens.extend(
                                quote! { ::ast_toolkit2::nibble::macros::#err::#var(::ast_toolkit2::nibble::macros::TryAsError::Parse(#ident)) },
                            );
                        } else {
                            tokens.extend(
                                quote! { ::ast_toolkit2::nibble::macros::#err::#var(::ast_toolkit2::nibble::macros::TryAsError::TryAs(#ident)) },
                            );
                        }
                    } else {
                        tokens.extend(quote! { ::ast_toolkit2::nibble::macros::#err::#var(#ident) });
                    }
                } else {
                    let res = Self(ident, info, *try_as_error, *i - 15, *total - 15).into_token_stream();
                    tokens.extend(quote! { ::ast_toolkit2::nibble::macros::Error16::Parser16(#res) });
                }
            }
        }

        Generator(err, &self.0[nth], try_as_error, nth, self.0.into_iter().filter(|f| !f.skip).count())
    }
}



/// A helper type that allows one to correctly generate error references.
pub struct BranchErr<'a, 'f>(pub Vec<&'a StructImpl<'f>>);

// Subdivisions
impl<'a, 'f> BranchErr<'a, 'f> {
    /// Returns something [`ToTokens`] that will generate a reference to the correct tuple error,
    /// possible nesting them, for type reasons.
    #[inline(always)]
    pub fn ty(&self) -> impl ToTokens {
        Generator {
            fields: &self.0,
            elem_fn: |struct_impl, tokens| struct_impl.err_ty().to_tokens(tokens),
            name_fn: |i| format!("Error{i}"),
            use_parens_instead_of_chevrons: false,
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
        struct Generator<'i>(&'i Ident, bool, usize, usize);
        impl<'i> ToTokens for Generator<'i> {
            fn to_tokens(&self, tokens: &mut TokenStream2) {
                let Self(ident, try_as_error, i, total) = self;

                // Don't bother if there's only 1 left
                if *total == 1 {
                    tokens.extend(quote! { #ident });
                    return;
                }

                // Do we write the inner or outer type?
                if *total <= 16 || *i < 15 {
                    let err = Ident::new(&format!("Error{}", (*total).min(16)), Span::call_site());
                    let var = Ident::new(&format!("Parser{}", i % 16 + 1), Span::call_site());
                    tokens.extend(quote! { ::ast_toolkit2::nibble::macros::#err::#var(#ident) });
                } else {
                    let res = Self(ident, *try_as_error, *i - 15, *total - 15).into_token_stream();
                    tokens.extend(quote! { ::ast_toolkit2::nibble::macros::Error16::Parser16(#res) });
                }
            }
        }

        Generator(err, try_as_error, nth, self.0.len())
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
                skip:   false,
            })
            .collect::<Vec<FieldInfo>>();

        // TODO make this nicer than a string comp one day
        assert_eq!(
            SeqErr(&fields).ty().into_token_stream().to_string(),
            ":: ast_toolkit2 :: nibble :: macros :: Error16 < < u0 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error \
             , < u1 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u2 as :: ast_toolkit2 :: nibble :: \
             Parsable < :: std :: primitive :: u8 >> :: Error , < u3 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: \
             Error , < u4 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u5 as :: ast_toolkit2 :: nibble :: \
             Parsable < :: std :: primitive :: u8 >> :: Error , < u6 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: \
             Error , < u7 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u8 as :: ast_toolkit2 :: nibble :: \
             Parsable < :: std :: primitive :: u8 >> :: Error , < u9 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: \
             Error , < u10 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u11 as :: ast_toolkit2 :: nibble :: \
             Parsable < :: std :: primitive :: u8 >> :: Error , < u12 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: \
             Error , < u13 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u14 as :: ast_toolkit2 :: nibble :: \
             Parsable < :: std :: primitive :: u8 >> :: Error , :: ast_toolkit2 :: nibble :: macros :: Error16 < < u15 as :: ast_toolkit2 :: nibble \
             :: Parsable < :: std :: primitive :: u8 >> :: Error , < u16 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: \
             Error , < u17 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u18 as :: ast_toolkit2 :: nibble :: \
             Parsable < :: std :: primitive :: u8 >> :: Error , < u19 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: \
             Error , < u20 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u21 as :: ast_toolkit2 :: nibble :: \
             Parsable < :: std :: primitive :: u8 >> :: Error , < u22 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: \
             Error , < u23 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u24 as :: ast_toolkit2 :: nibble :: \
             Parsable < :: std :: primitive :: u8 >> :: Error , < u25 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: \
             Error , < u26 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u27 as :: ast_toolkit2 :: nibble :: \
             Parsable < :: std :: primitive :: u8 >> :: Error , < u28 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: \
             Error , < u29 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , :: ast_toolkit2 :: nibble :: macros \
             :: Error16 < < u30 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u31 as :: ast_toolkit2 :: \
             nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u32 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: \
             u8 >> :: Error , < u33 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u34 as :: ast_toolkit2 :: \
             nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u35 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: \
             u8 >> :: Error , < u36 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u37 as :: ast_toolkit2 :: \
             nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u38 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: \
             u8 >> :: Error , < u39 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u40 as :: ast_toolkit2 :: \
             nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u41 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: \
             u8 >> :: Error , < u42 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u43 as :: ast_toolkit2 :: \
             nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u44 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: \
             u8 >> :: Error , :: ast_toolkit2 :: nibble :: macros :: Error16 < < u45 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive \
             :: u8 >> :: Error , < u46 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u47 as :: ast_toolkit2 \
             :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u48 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive \
             :: u8 >> :: Error , < u49 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u50 as :: ast_toolkit2 \
             :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u51 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive \
             :: u8 >> :: Error , < u52 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u53 as :: ast_toolkit2 \
             :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u54 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive \
             :: u8 >> :: Error , < u55 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u56 as :: ast_toolkit2 \
             :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u57 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive \
             :: u8 >> :: Error , < u58 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u59 as :: ast_toolkit2 \
             :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , :: ast_toolkit2 :: nibble :: macros :: Error4 < < u60 as :: \
             ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u61 as :: ast_toolkit2 :: nibble :: Parsable < :: std \
             :: primitive :: u8 >> :: Error , < u62 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u63 as :: \
             ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error > > > > >"
        );
        assert_eq!(
            SeqErr(&fields).constr(&Ident::new("err", Span::call_site()), false, 16).into_token_stream().to_string(),
            ":: ast_toolkit2 :: nibble :: macros :: Error16 :: Parser16 (:: ast_toolkit2 :: nibble :: macros :: Error16 :: Parser2 (err))"
        );
        assert_eq!(
            SeqErr(&fields).constr(&Ident::new("err", Span::call_site()), false, 33).into_token_stream().to_string(),
            ":: ast_toolkit2 :: nibble :: macros :: Error16 :: Parser16 (:: ast_toolkit2 :: nibble :: macros :: Error16 :: Parser16 (:: \
             ast_toolkit2 :: nibble :: macros :: Error16 :: Parser4 (err)))"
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
                skip:   false,
            })
            .collect::<Vec<FieldInfo>>();

        assert_eq!(
            SeqErr(&fields).ty().into_token_stream().to_string(),
            ":: ast_toolkit2 :: nibble :: macros :: Error16 < < u0 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error \
             , < u1 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u2 as :: ast_toolkit2 :: nibble :: \
             Parsable < :: std :: primitive :: u8 >> :: Error , < u3 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: \
             Error , < u4 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u5 as :: ast_toolkit2 :: nibble :: \
             Parsable < :: std :: primitive :: u8 >> :: Error , < u6 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: \
             Error , < u7 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u8 as :: ast_toolkit2 :: nibble :: \
             Parsable < :: std :: primitive :: u8 >> :: Error , < u9 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: \
             Error , < u10 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u11 as :: ast_toolkit2 :: nibble :: \
             Parsable < :: std :: primitive :: u8 >> :: Error , < u12 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: \
             Error , < u13 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u14 as :: ast_toolkit2 :: nibble :: \
             Parsable < :: std :: primitive :: u8 >> :: Error , :: ast_toolkit2 :: nibble :: macros :: Error16 < < u15 as :: ast_toolkit2 :: nibble \
             :: Parsable < :: std :: primitive :: u8 >> :: Error , < u16 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: \
             Error , < u17 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u18 as :: ast_toolkit2 :: nibble :: \
             Parsable < :: std :: primitive :: u8 >> :: Error , < u19 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: \
             Error , < u20 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u21 as :: ast_toolkit2 :: nibble :: \
             Parsable < :: std :: primitive :: u8 >> :: Error , < u22 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: \
             Error , < u23 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u24 as :: ast_toolkit2 :: nibble :: \
             Parsable < :: std :: primitive :: u8 >> :: Error , < u25 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: \
             Error , < u26 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u27 as :: ast_toolkit2 :: nibble :: \
             Parsable < :: std :: primitive :: u8 >> :: Error , < u28 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: \
             Error , < u29 as :: ast_toolkit2 :: nibble :: Parsable < :: std :: primitive :: u8 >> :: Error , < u30 as :: ast_toolkit2 :: nibble :: \
             Parsable < :: std :: primitive :: u8 >> :: Error > >"
        );
        assert_eq!(
            SeqErr(&fields).constr(&Ident::new("err", Span::call_site()), false, 30).into_token_stream().to_string(),
            ":: ast_toolkit2 :: nibble :: macros :: Error16 :: Parser16 (:: ast_toolkit2 :: nibble :: macros :: Error16 :: Parser16 (err))"
        );
    }
}

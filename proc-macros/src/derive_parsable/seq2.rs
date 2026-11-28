//  SEQUENCE v2.rs
//    by Lut99
//
//  Description:
//!   An improved version of `Parsable` generation for sequences that does not
//!   need auxillary types.
//

use std::cell::Cell;
use std::iter::Peekable;

use proc_macro2::{Punct, Spacing, Span, TokenStream as TokenStream2};
use quote::{ToTokens, quote};
use syn::spanned::Spanned as _;
use syn::{Error, Field, Fields, Generics, Ident, Visibility};

use super::OuterAttr;


/***** AUXILLARY *****/
/// A helper type that allows one to correctly generate error references.
pub struct Err<'f>(&'f Fields);

// Subdivisions
impl<'f> Err<'f> {
    /// Returns something [`ToTokens`] that will generate a reference to the correct tuple error,
    /// possible nesting them, for type reasons.
    #[inline(always)]
    pub fn ty(&self) -> impl ToTokens {
        struct Generator<'a, I: Iterator<Item = &'a Field>>(Cell<Option<&'a Field>>, Cell<Option<Peekable<I>>>);
        impl<'a, I: Iterator<Item = &'a Field>> ToTokens for Generator<'a, I> {
            fn to_tokens(&self, tokens: &mut TokenStream2) {
                let mut extra = self.0.take();
                let mut iter = self.1.take();
                if iter.is_none() {
                    unreachable!()
                }

                // Write the extra parameter first, if any
                let mut total: usize = 0;
                let mut res = TokenStream2::new();
                if let Some(extra) = extra.take() {
                    extra.ty.to_tokens(&mut res);
                    total += 1;
                }

                // First write the first fifteen parameters, those which we can always write
                for field in iter.as_mut().unwrap().take(15 - total) {
                    // Write a separating comma if we need to
                    if total > 0 {
                        res.extend([Punct::new(',', Spacing::Alone)]);
                    }

                    // Write the field's type
                    field.ty.to_tokens(&mut res);
                    total += 1;
                }

                // Check if the iterator would want to write at least _two_ more
                if let Some(sixteenth) = iter.as_mut().unwrap().next() {
                    res.extend([Punct::new(',', Spacing::Alone)]);
                    if iter.as_mut().unwrap().peek().is_some() {
                        // There's two more. Recurse instead of writing the sixteenth
                        Generator(Cell::new(Some(sixteenth)), Cell::new(iter.take())).to_tokens(&mut res);
                    } else {
                        // There's only one. Write the sixteenth element
                        sixteenth.ty.to_tokens(&mut res);
                    }
                    total += 1;
                };

                // Now write the total picture
                let err = Ident::new(&format!("Error{total}"), Span::call_site());
                tokens.extend(quote! { ::ast_toolkit2::nibble::macros::#err<#res> });
            }
        }

        Generator(Cell::new(None), Cell::new(Some(self.0.iter().peekable())))
    }

    /// Returns something [`ToTokens`] that will generate a reference to the correct tuple error,
    /// possible nesting them, for construction reasons.
    #[inline(always)]
    pub fn constr(&self, nth: usize) -> impl ToTokens {
        struct Generator(usize, usize);
        impl ToTokens for Generator {
            fn to_tokens(&self, tokens: &mut TokenStream2) {
                let Self(i, total) = self;
                println!("i = {i}, total = {total}");

                // Do we write the inner or outer type?
                if *total <= 16 || *i < 15 {
                    let err = Ident::new(&format!("Error{}", total.min(&16)), Span::call_site());
                    let var = Ident::new(&format!("Parser{}", i % 16 + 1), Span::call_site());
                    tokens.extend(quote! { ::ast_toolkit2::nibble::macros::#err::#var(err) });
                } else {
                    let res = Self(i - 15, total - 15).into_token_stream();
                    tokens.extend(quote! { ::ast_toolkit2::nibble::macros::Error16::Parser16(#res) });
                }
            }
        }

        Generator(nth, self.0.len())
    }
}





/***** LIBRARY *****/
/// Handles the implementation.
pub fn handle_impl(outer_attrs: &[OuterAttr], vis: Visibility, ident: Ident, gens: Generics, fields: Fields) -> Result<TokenStream2, Error> {
    todo!()
}





/***** TESTS *****/
#[cfg(test)]
mod tests {
    use syn::punctuated::Punctuated;
    use syn::{FieldsNamed, Path, PathArguments, PathSegment, Type, TypePath};

    use super::*;

    #[test]
    fn test_err_ty() {
        let mut fields = Punctuated::new();
        for i in 0..64 {
            fields.push(Field {
                attrs: Vec::new(),
                vis: Visibility::Inherited,
                modifiers: Default::default(),
                ident: None,
                colon_token: None,
                ty: Type::Path(TypePath {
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
                default: None,
            });
        }
        let fields = Fields::Named(FieldsNamed { brace_token: Default::default(), named: fields });

        // TODO make this nicer than a string comp one day
        assert_eq!(
            Err(&fields).ty().into_token_stream().to_string(),
            ":: ast_toolkit2 :: nibble :: macros :: Error16 < u0 , u1 , u2 , u3 , u4 , u5 , u6 , u7 , u8 , u9 , u10 , u11 , u12 , u13 , u14 , :: \
             ast_toolkit2 :: nibble :: macros :: Error16 < u15 , u16 , u17 , u18 , u19 , u20 , u21 , u22 , u23 , u24 , u25 , u26 , u27 , u28 , u29 \
             , :: ast_toolkit2 :: nibble :: macros :: Error16 < u30 , u31 , u32 , u33 , u34 , u35 , u36 , u37 , u38 , u39 , u40 , u41 , u42 , u43 , \
             u44 , :: ast_toolkit2 :: nibble :: macros :: Error16 < u45 , u46 , u47 , u48 , u49 , u50 , u51 , u52 , u53 , u54 , u55 , u56 , u57 , \
             u58 , u59 , :: ast_toolkit2 :: nibble :: macros :: Error4 < u60 , u61 , u62 , u63 > > > > >"
        );
        assert_eq!(
            Err(&fields).constr(16).into_token_stream().to_string(),
            ":: ast_toolkit2 :: nibble :: macros :: Error16 :: Parser16 (:: ast_toolkit2 :: nibble :: macros :: Error16 :: Parser2 (err))"
        );
        assert_eq!(
            Err(&fields).constr(33).into_token_stream().to_string(),
            ":: ast_toolkit2 :: nibble :: macros :: Error16 :: Parser16 (:: ast_toolkit2 :: nibble :: macros :: Error16 :: Parser16 (:: \
             ast_toolkit2 :: nibble :: macros :: Error16 :: Parser4 (err)))"
        );



        let mut fields = Punctuated::new();
        for i in 0..31 {
            fields.push(Field {
                attrs: Vec::new(),
                vis: Visibility::Inherited,
                modifiers: Default::default(),
                ident: None,
                colon_token: None,
                ty: Type::Path(TypePath {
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
                default: None,
            });
        }
        let fields = Fields::Named(FieldsNamed { brace_token: Default::default(), named: fields });

        assert_eq!(
            Err(&fields).ty().into_token_stream().to_string(),
            ":: ast_toolkit2 :: nibble :: macros :: Error16 < u0 , u1 , u2 , u3 , u4 , u5 , u6 , u7 , u8 , u9 , u10 , u11 , u12 , u13 , u14 , :: \
             ast_toolkit2 :: nibble :: macros :: Error16 < u15 , u16 , u17 , u18 , u19 , u20 , u21 , u22 , u23 , u24 , u25 , u26 , u27 , u28 , u29 \
             , u30 > >"
        );
        assert_eq!(
            Err(&fields).constr(30).into_token_stream().to_string(),
            ":: ast_toolkit2 :: nibble :: macros :: Error16 :: Parser16 (:: ast_toolkit2 :: nibble :: macros :: Error16 :: Parser16 (err))"
        );
    }
}

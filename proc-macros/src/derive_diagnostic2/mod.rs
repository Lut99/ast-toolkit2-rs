//  DERIVE DIAGNOSTIC - V2.rs
//    by Lut99
//
//  Description:
//!   Seconds version of the diagnostic derivation algorithm that holds no
//!   hands.
//!   
//!   I.e., it got too confusing and I needed to create abstractions to
//!   survive >.<
//

// Modules
mod attrs;
mod build;
mod flatten;
mod model;
#[path = "struct.rs"]
mod struct_impl;

// Imports
use attrs::parse_attrs;
use proc_macro2::{Span, TokenStream as TokenStream2};
use quote::{ToTokens, quote};
use struct_impl::StructImpl;
use syn::punctuated::Punctuated;
use syn::spanned::Spanned as _;
use syn::{Data, DataUnion, DeriveInput, Error, Fields, Ident, Token, Type};

use crate::common::{inject_trait_bound_with_args, split_for_impl_with_extra};


/***** HELPER FUNCTIONS *****/
/// Generate the field expansion of `Fields`
fn generate_field_expansion(variant: Option<&Ident>, fields: &Fields) -> TokenStream2 {
    let variant = variant.map(|i| quote! {::#i});
    match fields {
        Fields::Named(fields) => {
            let fields: Punctuated<&Ident, Token![,]> = fields.named.iter().map(|f| f.ident.as_ref().unwrap()).collect();
            quote! { Self #variant { #fields } }
        },
        Fields::Unnamed(fields) => {
            let fields: Punctuated<Ident, Token![,]> = (0..fields.unnamed.len()).map(|i| Ident::new(&format!("f{i}"), Span::call_site())).collect();
            quote! { Self #variant (#fields) }
        },
        Fields::Unit => {
            quote! { Self #variant }
        },
    }
}





/***** LIBRARY *****/
/// Main handler for the macro.
pub fn handle(item: TokenStream2) -> Result<TokenStream2, Error> {
    let DeriveInput { attrs, ident, data, mut generics, .. } = syn::parse2(item)?;

    match data {
        Data::Struct(s) => {
            // Build the inner impl
            let (dattrs, aattrs) = parse_attrs(&attrs)?;
            let struct_impl = StructImpl::new((&dattrs, &aattrs), &ident, &s.fields)?;

            // Generate the field expansion of the struct
            let self_expansion: TokenStream2 = generate_field_expansion(None, &s.fields);

            // Generate the generics
            let elemty = struct_impl.elemty();
            let to_inject: &[&str] = if elemty.is_none() { &["__E"] } else { &[] };
            inject_trait_bound_with_args(["ast_toolkit2", "diag", "Diagnostic"], to_inject, &mut generics);
            let (impl_gen, ty_gen, where_clauses) = split_for_impl_with_extra(to_inject, &generics);
            let elemty = elemty.map(<&Type>::into_token_stream).unwrap_or_else(|| quote! { __E });

            // Then build
            Ok(quote! {
                impl #impl_gen ::ast_toolkit2::diag::Diagnostic<#elemty> for #ident #ty_gen #where_clauses {
                    #[inline]
                    fn as_diag(&self) -> ::ast_toolkit2::diag::Diag<#elemty> {
                        #[allow(unused)]
                        let #self_expansion = self;
                        #struct_impl
                    }
                }
            })
        },
        Data::Enum(e) => {
            // Build the arm impls
            let mut overall_elemty: Option<Type> = None;
            let mut arms = TokenStream2::new();
            for variant in &e.variants {
                // Parse the variant attributes
                let (vdattrs, vaattrs) = parse_attrs(&variant.attrs)?;

                // Build the inner impl
                let struct_impl = StructImpl::new((&vdattrs, &vaattrs), &ident, &variant.fields)?;

                // Generate the field expansion of the struct
                let self_expansion: TokenStream2 = generate_field_expansion(Some(&variant.ident), &variant.fields);

                // See if all the element types are the same
                let elemty = struct_impl.elemty();
                if let Some(elemty) = elemty {
                    match &overall_elemty {
                        Some(overall_elemty) => {
                            if overall_elemty != elemty {
                                return Err(Error::new(elemty.span(), "Element types do not match"));
                            }
                        },
                        None => overall_elemty = Some(elemty.clone()),
                    }
                }

                // OK, build the impl
                arms.extend(quote! {
                    #[allow(unused)]
                    #self_expansion => { #struct_impl },
                });
            }

            // Prepare the generics
            let to_inject: &[&str] = if overall_elemty.is_none() { &["__E"] } else { &[] };
            inject_trait_bound_with_args(["ast_toolkit2", "diag", "Diagnostic"], to_inject, &mut generics);
            let (impl_gen, ty_gen, where_clauses) = split_for_impl_with_extra(to_inject, &generics);
            let elemty = overall_elemty.map(Type::into_token_stream).unwrap_or_else(|| quote! { __E });

            // Then build
            Ok(quote! {
                impl #impl_gen ::ast_toolkit2::diag::Diagnostic<#elemty> for #ident #ty_gen #where_clauses {
                    #[inline]
                    fn as_diag(&self) -> ::ast_toolkit2::diag::Diag<#elemty> {
                        match self {
                            #arms
                        }
                    }
                }
            })
        },
        Data::Union(DataUnion { union_token, .. }) => Err(Error::new(union_token.span, "Can only derive `Diagnostic` on structs or enums")),
    }
}

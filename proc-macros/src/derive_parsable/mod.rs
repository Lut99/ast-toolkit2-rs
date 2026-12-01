//  DERIVE PARSABLE.rs
//    by Lut99
//
//  Description:
//!   Implements the derive logic of the `nibble` parser.
//

// Submodules
mod as_ty;
mod attrs;
mod aux;
mod branch2;
mod enum2;
mod lit2;
mod seq2;
mod struct2;
mod term2;

// Imports
use attrs::{OuterAttr, StructAttribute as _, parse_parse_attrs};
use aux::{FieldInfo, StructTy, VariantInfo, inject_parsable_bound};
use enum2::EnumImpl;
use proc_macro2::TokenStream as TokenStream2;
use quote::{ToTokens, quote};
use struct2::StructImpl;
use syn::{Data, DataUnion, DeriveInput, Error, LitStr};


/***** HELPERS *****/
struct Whitespace<'a>(Option<&'a Option<LitStr>>);
impl<'a> ToTokens for Whitespace<'a> {
    #[inline]
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        let Some(regex) = self.0 else { return };

        // Either do it with regex generation, or with the global one
        if let Some(regex) = regex {
            tokens.extend(quote! {
                static WHITESPACE_REGEX: ::std::sync::LazyLock<::ast_toolkit2::nibble::macros::Regex> = ::std::sync::LazyLock::new(|| {
                    ::std::result::Result::unwrap(::ast_toolkit2::nibble::macros::Regex::new(#regex))
                });
                let whitespace_regex = &*WHITESPACE_REGEX;
            })
        } else {
            tokens.extend(quote! {
                let whitespace_regex = &*::ast_toolkit2::nibble::macros::WHITESPACE_REGEX;
            });
        }

        // Then run the match
        tokens.extend(quote! {
            let rem = if let Some(m) = ::ast_toolkit2::nibble::macros::Regex::find(whitespace_regex, ::ast_toolkit2::nibble::Slice::as_slice(&rem)) {
                ::ast_toolkit2::nibble::Slice::slice(rem, ::ast_toolkit2::nibble::macros::Match::end(&m)..)
            } else {
                rem
            };
        });
    }
}





/***** LIBRARY *****/
/// Main handler for the macro.
pub fn handle(item: TokenStream2) -> Result<TokenStream2, Error> {
    // Collect some general information
    let DeriveInput { attrs, vis: _, ident, mut generics, data } = syn::parse2(item)?;
    let attrs: Vec<OuterAttr> = parse_parse_attrs(&attrs)?;
    let recursive = OuterAttr::has_recursive(&attrs);

    // Handle each one individually
    match data {
        Data::Struct(s) => {
            // Collect some more general information
            let struct_ty = StructTy::from(&s.fields);
            let fields = s.fields.into_iter().enumerate().map(FieldInfo::try_from).collect::<Result<Vec<FieldInfo>, Error>>()?;

            // Just build a giant-ass struct out of it
            let struct_impl = StructImpl::new(recursive, &attrs, struct_ty, &fields)?;

            // Prepare generics
            inject_parsable_bound(&mut generics);
            let (impl_gen, ty_gen, where_bounds) = generics.split_for_impl();

            // With that, build the impl
            let err_ty = struct_impl.err_ty();
            let fmt_ty = struct_impl.fmt_ty();
            let expects_impl = struct_impl.expects_impl();
            let whitespace_impl = Whitespace(OuterAttr::has_whitespace(&attrs));
            let parse_impl = struct_impl.parse_impl(None);
            Ok(quote! {
                impl #impl_gen ::ast_toolkit2::nibble::Parsable<::std::primitive::u8> for #ident #ty_gen #where_bounds {
                    type Formatter = #fmt_ty;
                    type Error = #err_ty;

                    #[inline]
                    fn expects() -> Self::Formatter { #expects_impl }

                    #[inline]
                    fn parse(rem: ::ast_toolkit2::nibble::Slice<::std::primitive::u8>) -> ::std::result::Result<(Self, ::ast_toolkit2::nibble::Slice<::std::primitive::u8>), ::ast_toolkit2::nibble::error::NibbleError<Self::Formatter, Self::Error>> {
                        #whitespace_impl
                        ::std::result::Result::Ok({ #parse_impl })
                    }
                }
            })
        },
        Data::Enum(e) => {
            // Collect some more general information
            let vars = e.variants.into_iter().map(VariantInfo::try_from).collect::<Result<Vec<VariantInfo>, Error>>()?;

            // Just build a giant-ass struct out of it
            let enum_impl = EnumImpl::new(recursive, &attrs, &vars)?;

            // Prepare generics
            inject_parsable_bound(&mut generics);
            let (impl_gen, ty_gen, where_bounds) = generics.split_for_impl();

            // With that, build the impl
            let err_ty = enum_impl.err_ty();
            let fmt_ty = enum_impl.fmt_ty();
            let expects_impl = enum_impl.expects_impl();
            let whitespace_impl = Whitespace(OuterAttr::has_whitespace(&attrs));
            let parse_impl = enum_impl.parse_impl();
            Ok(quote! {
                impl #impl_gen ::ast_toolkit2::nibble::Parsable<::std::primitive::u8> for #ident #ty_gen #where_bounds {
                    type Formatter = #fmt_ty;
                    type Error = #err_ty;

                    #[inline]
                    fn expects() -> Self::Formatter { #expects_impl }

                    #[inline]
                    fn parse(rem: ::ast_toolkit2::nibble::Slice<::std::primitive::u8>) -> ::std::result::Result<(Self, ::ast_toolkit2::nibble::Slice<::std::primitive::u8>), ::ast_toolkit2::nibble::error::NibbleError<Self::Formatter, Self::Error>> {
                        #whitespace_impl
                        #parse_impl
                    }
                }
            })
        },
        Data::Union(DataUnion { union_token, .. }) => Err(Error::new(union_token.span, "Can only derive `Parsable` on structs or enums")),
    }
}

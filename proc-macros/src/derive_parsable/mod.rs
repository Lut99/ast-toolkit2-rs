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
use syn::{Data, DataUnion, DeriveInput, Error, Type};


/***** HELPERS *****/
#[derive(Clone, Copy)]
struct Complete<'w>(Whitespace<'w>, bool);
impl<'w> ToTokens for Complete<'w> {
    #[inline]
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        // Check whether to generator
        if !self.1 {
            return;
        }

        // Do whitespace first, if any
        self.0.to_tokens(tokens);

        // Assert that `rem` is actually non-empty
        tokens.extend(quote! {
            if !::ast_toolkit2::nibble::Slice::is_empty(&rem) {
                let mut loc = ::ast_toolkit2::nibble::Slice::error_loc(&rem);
                loc.range.len = ::ast_toolkit2::loc::Length::Fixed(1);
                return ::std::result::Result::Err(::ast_toolkit2::nibble::error::NibbleError::Unmatched(
                    <Self as ::ast_toolkit2::nibble::Parsable<::std::primitive::u8>>::expects(),
                    loc,
                ));
            }
        });
    }
}



#[derive(Clone, Copy)]
struct Whitespace<'a>(Option<&'a Option<Type>>);
impl<'a> ToTokens for Whitespace<'a> {
    #[inline]
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        let Some(ty) = self.0 else { return };

        // Either do it with regex generation, or with the global one
        if let Some(ty) = ty {
            // We parse as another type to pop
            tokens.extend(quote! {
                ::ast_toolkit2::nibble::macros::assert_infallible::<#ty, ::std::primitive::u8>();
                let rem = match <#ty as ::ast_toolkit2::nibble::Parsable::<::std::primitive::u8>>::parse(rem) {
                    ::std::result::Result::Ok((_, rem)) => rem,
                    ::std::result::Result::Err(::ast_toolkit2::nibble::error::NibbleError::Unmatched(_, _) | ::ast_toolkit2::nibble::error::NibbleError::NotEnough(_, _, _)) => rem,
                    // No need to handle the extra branch, we enforce the error type is the never type
                };
            })
        } else {
            // We use `Slice`'s method for this
            tokens.extend(quote! {
                let rem = ::ast_toolkit2::nibble::Slice::pop_whitespace(rem);
            });
        }
    }
}





/***** LIBRARY *****/
/// Main handler for the macro.
pub fn handle(item: TokenStream2) -> Result<TokenStream2, Error> {
    // Collect some general information
    let DeriveInput { attrs, vis: _, ident, mut generics, data } = syn::parse2(item)?;
    let attrs: Vec<OuterAttr> = parse_parse_attrs(&attrs)?;
    let recursive = OuterAttr::has_recursive(&attrs);

    // Prepare some generators
    let whitespace_impl = Whitespace(OuterAttr::has_whitespace(&attrs));
    let complete_impl = Complete(whitespace_impl, OuterAttr::has_complete(&attrs));

    // Handle each one individually
    match data {
        Data::Struct(s) => {
            // Collect some more general information
            let struct_ty = StructTy::from(&s.fields);
            let fields = FieldInfo::from_fields(s.fields)?;

            // Just build a giant-ass struct out of it
            let struct_impl = StructImpl::new(complete_impl, recursive, &attrs, struct_ty, &fields)?;

            // Prepare generics
            inject_parsable_bound(&mut generics);
            let (impl_gen, ty_gen, where_bounds) = generics.split_for_impl();

            // With that, build the impl
            let err_ty = struct_impl.err_ty();
            let fmt_ty = struct_impl.fmt_ty();
            let expects_impl = struct_impl.expects_impl();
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
            let enum_impl = EnumImpl::new(complete_impl, recursive, &attrs, &vars)?;

            // Prepare generics
            inject_parsable_bound(&mut generics);
            let (impl_gen, ty_gen, where_bounds) = generics.split_for_impl();

            // With that, build the impl
            let err_ty = enum_impl.err_ty();
            let fmt_ty = enum_impl.fmt_ty();
            let expects_impl = enum_impl.expects_impl();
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
        Data::Union(DataUnion { union_token, .. }) => Err(Error::new(union_token.span, "Can only derive `Parser` on structs or enums")),
    }
}

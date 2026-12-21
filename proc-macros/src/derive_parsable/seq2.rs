//  SEQUENCE v2.rs
//    by Lut99
//
//  Description:
//!   An improved version of `Parser` generation for sequences that does not
//!   need auxillary types.
//

use proc_macro2::TokenStream as TokenStream2;
use quote::{ToTokens, quote};
use syn::punctuated::Punctuated;
use syn::{Expr, Ident, Token};

use super::Complete;
use super::attrs::StructAttribute;
use super::aux::{ExtraPath, FieldInfo, StructTy, tys};


/***** HELPERS *****/
enum ExpectsStringOrFormatter<'f> {
    Expects(&'f Expr),
    Formatter(tys::SeqFmt<'static, 'f>),
}





/***** SUBDIVISIONS *****/
/// Generates the formatter type for [`SeqImpl`].
pub struct FmtTyImpl<'f>(ExpectsStringOrFormatter<'f>);
impl<'f> ToTokens for FmtTyImpl<'f> {
    #[inline(always)]
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        match &self.0 {
            ExpectsStringOrFormatter::Expects(_) => tokens.extend(quote! { &'static ::std::primitive::str }),
            ExpectsStringOrFormatter::Formatter(f) => f.ty().to_tokens(tokens),
        }
    }
}

/// Generates the error type for [`SeqImpl`].
pub struct ErrTyImpl<'f>(tys::SeqErr<'f>);
impl<'f> ToTokens for ErrTyImpl<'f> {
    #[inline(always)]
    fn to_tokens(&self, tokens: &mut TokenStream2) { self.0.ty().to_tokens(tokens) }
}



/// Generates the formatter constructor for [`SeqImpl`].
pub struct ExpectsImpl<'f>(ExpectsStringOrFormatter<'f>);
impl<'f> ToTokens for ExpectsImpl<'f> {
    #[inline(always)]
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        match &self.0 {
            ExpectsStringOrFormatter::Expects(e) => e.to_tokens(tokens),
            ExpectsStringOrFormatter::Formatter(f) => f.constr().to_tokens(tokens),
        }
    }
}

/// Generates the parser implementation for [`SeqImpl`].
pub struct ParseImpl<'p, 'a, 'c, 'f>(Option<&'p Ident>, &'a SeqImpl<'c, 'f>);
impl<'p, 'a, 'c, 'f> ToTokens for ParseImpl<'p, 'a, 'c, 'f> {
    #[inline(always)]
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        // Go through all of the (unskipped) fields and generate impls for them
        let err = tys::SeqErr(self.1.recursive, self.1.fields);
        let mut i: usize = 0;
        for field in self.1.fields {
            // If it's skipped, generate the default instead
            let name = &field.name;
            let ty = &field.parsed_ty();
            let err_ident = Ident::new("err", name.span());
            if field.skip {
                tokens.extend(quote! { let #name = <#ty as ::std::default::Default>::default(); });
                if field.as_ty.is_some() {
                    let og_ty = &field.ty;
                    if field.try_as {
                        let err_constr = err.constr(&err_ident, true, false, i);
                        tokens.extend(quote! {
                            let #name: #og_ty = ::std::result::Result::map_err(
                                ::std::convert::TryFrom::try_from(#name),
                                #[allow(unreachable_code)]
                                |err| ::ast_toolkit2::nibble::error::NibbleError::Error(#err_constr),
                            )?;
                        });
                    } else {
                        tokens.extend(quote! {
                            let #name: #og_ty = ::std::convert::From::from(#name);
                        });
                    }
                }
                continue;
            }

            // Generate the parse block first using the parsing type
            if field.cut {
                let err_constr = err.constr(&err_ident, false, true, i);
                tokens.extend(quote! {
                    let (#name, rem) = ::std::result::Result::map_err(
                        <#ty as ::ast_toolkit2::nibble::Parsable<::std::primitive::u8>>::parse(rem),
                        #[allow(unreachable_code)]
                        |err| #err_constr,
                    )?;
                })
            } else {
                let err_constr = err.constr(&err_ident, false, false, i);
                tokens.extend(quote! {
                    let (#name, rem) = ::ast_toolkit2::nibble::error::ResultExt::map_nerr(
                        ::ast_toolkit2::nibble::error::ResultExt::map_fmt(
                            <#ty as ::ast_toolkit2::nibble::Parsable<::std::primitive::u8>>::parse(rem),
                            |_| <Self as ::ast_toolkit2::nibble::Parsable<::std::primitive::u8>>::expects()
                        ),
                        #[allow(unreachable_code)]
                        |err| #err_constr,
                    )?;
                });
            }

            // If the parsed type was a different type than the field type, run a conversion
            if field.as_ty.is_some() {
                let og_ty = &field.ty;
                if field.try_as {
                    let err_constr = err.constr(&err_ident, true, false, i);
                    tokens.extend(quote! {
                        let #name: #og_ty = ::std::result::Result::map_err(
                            ::std::convert::TryFrom::try_from(#name),
                            #[allow(unreachable_code)]
                            |err| ::ast_toolkit2::nibble::error::NibbleError::Error(#err_constr),
                        )?;
                    });
                } else {
                    tokens.extend(quote! {
                        let #name: #og_ty = ::std::convert::From::from(#name);
                    });
                }
            }

            // Increment the counter to mark a non-skipped field was processed
            i += 1;
        }

        // Inject the completeness test
        self.1.complete.to_tokens(tokens);

        // Build the final call
        let extra_path = ExtraPath(self.0);
        let fields = self.1.fields.into_iter().map(|f| &f.name).collect::<Punctuated<&Ident, Token![,]>>();
        match self.1.struct_ty {
            StructTy::Named => tokens.extend(quote! { (Self #extra_path { #fields }, rem) }),
            StructTy::Unnamed => tokens.extend(quote! { (Self #extra_path(#fields), rem) }),
            StructTy::Unit => tokens.extend(quote! { (Self #extra_path, rem) }),
        }
    }
}





/***** LIBRARY *****/
/// Helper struct for generating sequence implementations.
pub struct SeqImpl<'c, 'f> {
    /// The generator for the complete-input-consumed test.
    complete:  Complete<'c>,
    /// Whether the main type does auxillary type erasure or not.
    recursive: bool,
    /// Any overriding expects-strings.
    expects:   Option<&'f Expr>,
    /// The type of the struct.
    struct_ty: StructTy,
    /// The fields to build the derivation around.
    fields:    &'f [FieldInfo],
}

// Constructors
impl<'c, 'f> SeqImpl<'c, 'f> {
    /// Constructor for a SeqImpl.
    ///
    /// # Arguments
    /// - `recursive`: Whether the main type does auxillary type erasure or not.
    /// - `attrs`: The list attributes to get some toplevel options of.
    /// - `struct_ty`: The type of struct syntax used.
    /// - `fields`: The fields for which to derive the sequence.
    #[inline]
    pub fn new<A: StructAttribute>(
        complete: Complete<'c>,
        recursive: bool,
        attrs: &'f [A],
        struct_ty: StructTy,
        fields: &'f [FieldInfo],
    ) -> Option<Self> {
        // Consider if this is a struct
        if A::has_term(attrs).is_none() && A::has_as(attrs).is_none() && A::has_try_as(attrs).is_none() {
            let expects = A::has_expects(attrs);
            Some(Self { complete, recursive, expects, struct_ty, fields })
        } else {
            None
        }
    }
}

// Subdivisions - Types
impl<'c, 'f> SeqImpl<'c, 'f> {
    /// Generates the type of the formatter for this SeqImpl.
    #[inline]
    pub fn fmt_ty(&self) -> FmtTyImpl<'f> {
        FmtTyImpl(
            self.expects
                .map(ExpectsStringOrFormatter::Expects)
                .unwrap_or_else(|| ExpectsStringOrFormatter::Formatter(tys::SeqFmt(None, self.fields))),
        )
    }

    /// The type of the error for this implementation.
    #[inline(always)]
    pub const fn err_ty(&self) -> ErrTyImpl<'f> { ErrTyImpl(tys::SeqErr(self.recursive, self.fields)) }
}

// Subdivisions - Impls
impl<'c, 'f> SeqImpl<'c, 'f> {
    /// Generates the `expects()`-impl for this SeqImpl.
    #[inline]
    pub fn expects_impl(&self) -> ExpectsImpl<'f> {
        ExpectsImpl(
            self.expects
                .map(ExpectsStringOrFormatter::Expects)
                .unwrap_or_else(|| ExpectsStringOrFormatter::Formatter(tys::SeqFmt(None, self.fields))),
        )
    }

    /// Generates the `parse()`-impl for this SeqImpl.
    #[inline(always)]
    pub const fn parse_impl<'p>(&self, extra_path: Option<&'p Ident>) -> ParseImpl<'p, '_, 'c, 'f> { ParseImpl(extra_path, self) }
}

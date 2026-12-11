//  FLATTEN.rs
//    by Lut99
//
//  Description:
//!   Implements the flattened implementation.
//

use std::borrow::Cow;

use proc_macro2::TokenStream as TokenStream2;
use quote::{ToTokens, quote};
use syn::punctuated::Punctuated;
use syn::{Error, Expr, ExprPath, Fields, Ident, Path, PathArguments, PathSegment, Type};

use super::attrs::{AnnotAttr, DiagAttr};


/***** LIBRARY *****/
pub struct FlattenImpl<'a> {
    ty:    Option<&'a Type>,
    field: Cow<'a, Expr>,
}

// Constructors
impl<'a> FlattenImpl<'a> {
    /// Constructor for the FlattenImpl.
    ///
    /// # Arguments
    /// - `attrs`: The collection of parsed diag- and annotation attributes.
    /// - `fields`: The fields to build the impl around.
    ///
    /// # Returns
    /// An instance of `Self` if that's what the attributes foretold, or else [`None`].
    pub fn new<'f>(attrs: (&'a [DiagAttr], &'a [Vec<AnnotAttr>]), fields: &'f Fields) -> Result<Option<Self>, Error> {
        if let Some((ty, expr, span)) = DiagAttr::has_flatten(attrs.0) {
            if !attrs.1.is_empty() {
                return Err(Error::new(span, "Cannot use `#[diag(flatten)]` with any other attribute"));
            }
            let field = match expr {
                Some(expr) => Cow::Borrowed(expr),
                None => {
                    if fields.len() != 1 {
                        return Err(Error::new(
                            span,
                            &format!("If there's not precisely one field, please manually provide the field to flatten the implementation"),
                        ));
                    }
                    let ident = fields.into_iter().next().unwrap().ident.clone().unwrap_or_else(|| Ident::new("f0", span));
                    Cow::Owned(Expr::Path(ExprPath {
                        attrs: Vec::new(),
                        qself: None,
                        path:  Path {
                            leading_colon: None,
                            segments:      {
                                let mut segs = Punctuated::new();
                                segs.push(PathSegment { ident, arguments: PathArguments::None });
                                segs
                            },
                        },
                    }))
                },
            };
            Ok(Some(Self { ty: ty.as_ref(), field }))
        } else {
            Ok(None)
        }
    }
}

// Impl
impl<'a> FlattenImpl<'a> {
    /// Gets the element type from this impl.
    #[inline(always)]
    pub const fn elemty(&self) -> Option<&'a Type> { self.ty }
}
impl<'a> ToTokens for FlattenImpl<'a> {
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        let field = self.field.as_ref();
        tokens.extend(quote! { ::ast_toolkit2::diag::Diagnostic::as_diag(#field) });
    }
}

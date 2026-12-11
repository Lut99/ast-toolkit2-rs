//  BUILD.rs
//    by Lut99
//
//  Description:
//!   Implements the standard building of a diagnostic for a struct-like impl.
//

use proc_macro2::TokenStream as TokenStream2;
use quote::ToTokens;
use syn::{Error, Fields, Ident, Type};

use super::attrs::{AnnotAttr, DiagAttr};
use super::model::Diag;


/***** LIBRARY *****/
pub struct BuildImpl {
    /// The diag to render.
    diag: Diag,
}

// Constructors
impl BuildImpl {
    /// Constructor for the BuildImpl.
    ///
    /// # Arguments
    /// - `attrs`: The collection of parsed diag- and annotation attributes.
    /// - `ident`: The main identifier of the thing we're implementing for, for error reasons.
    ///
    /// # Returns
    /// An instance of `Self` if that's what the attributes foretold, or else [`None`].
    pub fn new<'a, 'f>(attrs: (&'a [DiagAttr], &'a [Vec<AnnotAttr>]), ident: &'f Ident, fields: &'f Fields) -> Result<Option<Self>, Error> {
        if DiagAttr::has_flatten(attrs.0).is_none() {
            let diag = Diag::from_attrs(attrs.0, attrs.1, ident.span(), fields)?;
            Ok(Some(Self { diag }))
        } else {
            Ok(None)
        }
    }
}

// Impl
impl BuildImpl {
    /// Gets the element type from this impl.
    #[inline]
    pub fn elemty(&self) -> Option<&Type> { self.diag.annots.iter().filter_map(|a| a.repl.as_ref().map(|(ty, _)| ty)).next() }
}
impl ToTokens for BuildImpl {
    #[inline(always)]
    fn to_tokens(&self, tokens: &mut TokenStream2) { self.diag.to_tokens(tokens) }
}

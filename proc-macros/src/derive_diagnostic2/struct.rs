//  STRUCT.rs
//    by Lut99
//
//  Description:
//!   Implements struct implementation for the Diagnostic derive macro.
//

use proc_macro2::TokenStream as TokenStream2;
use quote::ToTokens;
use syn::{Error, Fields, Ident, Type};

use super::attrs::{AnnotAttr, DiagAttr};
use super::build::BuildImpl;
use super::flatten::FlattenImpl;


/***** LIBRARY *****/
pub enum StructImpl<'a> {
    /// It's a straightforward new build.
    Build(BuildImpl),
    /// It's a flattened implementation.
    Flatten(FlattenImpl<'a>),
}

// Constructors
impl<'a> StructImpl<'a> {
    /// Constructor for the StructImpl.
    ///
    /// # Arguments
    /// - `attrs`: The collection of parsed diag- and annotation attributes.
    /// - `ident`: The main identifier of the thing we're implementing for, for error reasons.
    /// - `fields`: The fields to build the impl around.
    ///
    /// # Returns
    /// An instance of `Self` if that's what the attributes foretold, or else [`None`].
    pub fn new<'f>(attrs: (&'a [DiagAttr], &'a [Vec<AnnotAttr>]), ident: &'f Ident, fields: &'f Fields) -> Result<Self, Error> {
        if let Some(build) = BuildImpl::new(attrs, ident, fields)? {
            Ok(Self::Build(build))
        } else if let Some(flatten) = FlattenImpl::new(attrs, fields)? {
            Ok(Self::Flatten(flatten))
        } else {
            unreachable!()
        }
    }
}

// Impl
impl<'a> StructImpl<'a> {
    /// Gets the element type from this impl.
    #[inline]
    pub fn elemty(&self) -> Option<&Type> {
        match self {
            Self::Build(b) => b.elemty(),
            Self::Flatten(f) => f.elemty(),
        }
    }
}
impl<'a> ToTokens for StructImpl<'a> {
    #[inline]
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        match self {
            Self::Build(b) => b.to_tokens(tokens),
            Self::Flatten(f) => f.to_tokens(tokens),
        }
    }
}

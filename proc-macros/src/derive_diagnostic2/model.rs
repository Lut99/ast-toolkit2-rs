//  MODEL.rs
//    by Lut99
//
//  Description:
//!   The model we're building.
//

use proc_macro2::{Span, TokenStream as TokenStream2};
use quote::{ToTokens, quote};
use syn::punctuated::Punctuated;
use syn::{Error, Expr, ExprPath, Fields, Ident, Path, PathArguments, PathSegment, Token, Type};

use super::attrs::{AnnotAttr, DiagAttr, FormattedString};


/***** HELPERS *****/
/// Finds the only field OR the field named "loc"
fn find_only_field_or_loc(span: Span, fields: &Fields) -> Result<Expr, Error> {
    match fields {
        Fields::Named(_) => Ok(Expr::Path(ExprPath {
            attrs: Vec::new(),
            qself: None,
            path:  Path {
                leading_colon: None,
                segments:      {
                    let mut segs = Punctuated::new();
                    segs.push(PathSegment { ident: Ident::new("loc", Span::call_site()), arguments: PathArguments::None });
                    segs
                },
            },
        })),

        Fields::Unnamed(u) => {
            if u.unnamed.len() != 1 {
                return Err(Error::new(
                    span,
                    &format!("If you didn't specify a specific `loc`-field, either give one unnamed field or name a field `loc`"),
                ));
            }
            Ok(Expr::Path(ExprPath {
                attrs: Vec::new(),
                qself: None,
                path:  Path {
                    leading_colon: None,
                    segments:      {
                        let mut segs = Punctuated::new();
                        segs.push(PathSegment { ident: Ident::new("f0", Span::call_site()), arguments: PathArguments::None });
                        segs
                    },
                },
            }))
        },

        Fields::Unit => {
            return Err(Error::new(
                span,
                &format!("If you didn't specify a specific `loc`-field, either give one unnamed field or name a field `loc`"),
            ));
        },
    }
}





/***** LIBRARY *****/
/// Shadows the original `ast-toolkit2`s `Diag`.
pub struct Diag {
    /// The main severity
    pub sev:   Severity,
    /// The main code
    pub code:  Option<FormattedString>,
    /// The main message
    pub msg:   Option<FormattedString>,
    /// Notes stuck to the message.
    pub notes: Vec<FormattedString>,

    /// A list of annotations
    pub annots: Vec<Annotation>,
}
impl Diag {
    /// Builds a new Diag from a list of [`DiagAttr`]s and [`AnnotAttr`]s.
    pub fn from_attrs(diags: &[DiagAttr], annotations: &[Vec<AnnotAttr>], ident: Span, fields: &Fields) -> Result<Self, Error> {
        // Get some preliminary data
        let sev: Severity = DiagAttr::has_severity(&diags)
            .ok_or_else(|| Error::new(ident, "No severity specified (specify `error`, `help`, `suggestion` or `warn`/`warning`)"))?;

        // Build the annotations
        let mut annots = Vec::with_capacity(1 + annotations.len());
        if let Some(loc) = DiagAttr::has_loc(diags) {
            let loc = match loc {
                Some(loc) => loc.clone(),
                None => find_only_field_or_loc(ident, fields)?,
            };
            annots.push(Annotation { repl: None, msg: None, loc, sev });
        }
        annots.extend(annotations.into_iter().map(|a| Annotation::from_attrs(ident, a)).collect::<Result<Vec<Annotation>, Error>>()?);

        // Build Self
        Ok(Self {
            sev,
            code: DiagAttr::has_code(&diags).cloned(),
            msg: DiagAttr::has_message(&diags).cloned(),
            notes: DiagAttr::notes(&diags).cloned().collect(),

            annots,
        })
    }
}
impl ToTokens for Diag {
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        let Self { sev, code, msg, notes, annots } = self;

        // Prepare several format strings
        let code = match code {
            Some(code) => quote! { ::std::option::Option::Some(#code) },
            None => quote! { ::std::option::Option::None },
        };
        let msg = match msg {
            Some(msg) => msg.into_token_stream(),
            None => quote! { std::string::ToString::to_string(self) },
        };
        let notes: Punctuated<TokenStream2, Token![,]> = notes.into_iter().map(|note| note.into_token_stream()).collect();
        let annots: Punctuated<TokenStream2, Token![,]> = annots.into_iter().map(<&Annotation>::into_token_stream).collect();

        // Build the impl
        tokens.extend(quote! {
            ::ast_toolkit2::diag::Diag {
                theme: ::ast_toolkit2::diag::Theme::PLAIN,

                sev: #sev,
                code: #code,
                msg: #msg,
                notes: ::std::vec![#notes],

                annots: ::std::vec![#annots],
            }
        });
    }
}



/// Shadows the original `ast-toolkit2`s `Annotation`.
pub struct Annotation {
    /// The replacement (if any)
    pub repl: Option<(Type, Expr)>,
    /// The message (if any)
    pub msg:  Option<FormattedString>,
    /// The severity
    pub sev:  Severity,
    /// The location expression
    pub loc:  Expr,
}
impl Annotation {
    /// Builds a new Annotation from a list of [`AnnotAttr`]s.
    pub fn from_attrs(ident: Span, annots: &[AnnotAttr]) -> Result<Self, Error> {
        Ok(Self {
            repl: AnnotAttr::has_replace(&annots).map(|(t, e)| (t.clone(), e.clone())),
            msg:  AnnotAttr::has_message(&annots).cloned(),
            sev:  AnnotAttr::has_severity(&annots)
                .ok_or_else(|| Error::new(ident, "No severity specified (specify `error`, `help`, `suggestion` or `warn`/`warning`)"))?,
            loc:  AnnotAttr::has_loc(&annots).ok_or_else(|| Error::new(ident, "No `loc` specified"))?.clone(),
        })
    }
}
impl ToTokens for Annotation {
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        let Self { repl, msg, sev, loc } = self;

        // Pre-process the replacement & msg expressions
        let repl = match repl {
            Some((ty, repl)) => quote! { ::std::option::Option::Some(::std::convert::Into::<::std::vec::Vec<#ty>>::into(#repl)) },
            None => quote! { ::std::option::Option::None },
        };
        let msg = match msg {
            Some(msg) => quote! { ::std::option::Option::Some(#msg) },
            None => quote! { ::std::option::Option::None },
        };

        // Build the impl
        tokens.extend(quote! {
            ::ast_toolkit2::diag::Annotation {
                repl: #repl,
                msg: #msg,
                sev: #sev,
                loc: ::ast_toolkit2::loc::Located::loc(&#loc),
            }
        });
    }
}



/// Shadows the original `ast-toolkit2`s `Severity`
#[derive(Clone, Copy, Eq, PartialEq)]
pub enum Severity {
    Error,
    Help,
    Suggestion,
    Warning,
}
impl ToTokens for Severity {
    #[inline]
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        match self {
            Self::Error => tokens.extend(quote! { ::ast_toolkit2::diag::Severity::Error }),
            Self::Help => tokens.extend(quote! { ::ast_toolkit2::diag::Severity::Help }),
            Self::Suggestion => tokens.extend(quote! { ::ast_toolkit2::diag::Severity::Suggestion }),
            Self::Warning => tokens.extend(quote! { ::ast_toolkit2::diag::Severity::Warning }),
        }
    }
}

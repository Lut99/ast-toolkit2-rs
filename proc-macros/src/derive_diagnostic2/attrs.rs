//  ATTRIBUTES.rs
//    by Lut99
//
//  Description:
//!   Defines attributes for the `Diagnostic` proc macro.
//

use proc_macro2::{Span, TokenStream as TokenStream2};
use quote::{ToTokens, quote};
use syn::parse::{Parse, ParseStream, Parser as _};
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::token::Paren;
use syn::visit_mut::VisitMut;
use syn::{Attribute, Error, Expr, ExprLit, ExprPath, Ident, Lit, LitStr, Meta, Path, PathArguments, PathSegment, Stmt, Token, Type, parenthesized};

use super::model::Severity;


/***** VISITORS *****/
/// Visits our syntax for unnamed fields and replaces it with an actual name.
struct UnnamedFieldVisitor;
impl VisitMut for UnnamedFieldVisitor {
    fn visit_expr_mut(&mut self, expr: &mut Expr) {
        // Delve to discover any expression of the shape `{ <LITINT> }`
        let Expr::Block(block) = expr else { return syn::visit_mut::visit_expr_mut(self, expr) };
        let [stmt] = block.block.stmts.as_mut_slice() else { return self.visit_expr_block_mut(block) };
        let Stmt::Expr(inner, _) = stmt else { return self.visit_stmt_mut(stmt) };
        let Expr::Lit(ExprLit { attrs: _, lit: Lit::Int(lit) }) = inner else { return self.visit_expr_mut(inner) };

        // Translate it into a field identifier
        *expr = Expr::Path(ExprPath {
            attrs: block.attrs.drain(..).collect(),
            qself: None,
            path:  Path {
                leading_colon: None,
                segments:      {
                    let mut segs = Punctuated::new();
                    segs.push(PathSegment {
                        ident:     Ident::new(&format!("f{}", lit.base10_digits()), lit.span()),
                        arguments: PathArguments::None,
                    });
                    segs
                },
            },
        });
    }
}





/***** PARSING FUNCTIONS *****/
/// Parses a loc expressions (either `loc = ...` or just `loc`, which aliases to `loc = loc`).
fn parse_loc_expr(input: ParseStream) -> Result<Option<Expr>, Error> {
    if input.parse::<Token![=]>().is_ok() {
        let mut expr = input.parse::<Expr>()?;
        UnnamedFieldVisitor.visit_expr_mut(&mut expr);
        Ok(Some(expr))
    } else if input.is_empty() {
        Ok(None)
    } else {
        Err(input.error("Expected either nothing or `= <expr>`"))
    }
}





/***** AUXILLARY TYPES *****/
/// Formatted string representation.
#[derive(Clone)]
pub struct FormattedString(LitStr, Vec<(Token![,], Expr)>);
impl Parse for FormattedString {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        fn parenthesized(input: ParseStream) -> Result<(Paren, LitStr, Vec<(Token![,], Expr)>), Error> {
            let content;
            let parens = parenthesized!(content in input);
            let mut expr: Punctuated<Expr, Token![,]> = Punctuated::parse_terminated(&content)?;
            if !content.is_empty() {
                return Err(content.error("Unexpected tokens after expression"));
            }
            // Ensure to process `{0}` and such
            for expr in &mut expr {
                UnnamedFieldVisitor.visit_expr_mut(expr);
            }
            // The first must be a string literal
            let mut iter = expr.into_iter();
            let first = iter.next().ok_or_else(|| Error::new(Span::call_site(), "Expected at least a format string literal"))?;
            let first_span = first.span();
            let Expr::Lit(ExprLit { lit: Lit::Str(s), .. }) = first else {
                return Err(Error::new(first_span, "First argument must be a string literal"));
            };
            Ok((parens, s, iter.map(|e| (Default::default(), e)).collect()))
        }


        if let Ok(lit) = input.parse::<LitStr>() {
            Ok(Self(lit, Vec::new()))
        } else if let Ok((_, lit, exprs)) = parenthesized(input) {
            Ok(Self(lit, exprs))
        } else {
            Err(input.error("Expected string literal or format expression wrapped in parenthesis (`()`)"))
        }
    }
}
impl ToTokens for FormattedString {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        let fmt = &self.0;
        let exprs: TokenStream2 = self.1.iter().map(|(c, e)| quote! { #c #e }).collect();
        tokens.extend(quote! { ::std::format!(#fmt #exprs) });
    }
}





/***** LIBRARY FUNCTIONS *****/
/// Given a list of attributes, parses a [`Diag`] out of it.
///
/// This function will ignore [`DiagAttr::Flatten`].
pub fn parse_attrs(attrs: &[Attribute]) -> Result<(Vec<DiagAttr>, Vec<Vec<AnnotAttr>>), Error> {
    // Parse the lists of attributes
    let mut diags: Vec<DiagAttr> = Vec::new();
    let mut annots: Vec<Vec<AnnotAttr>> = Vec::new();
    for attr in attrs {
        match &attr.meta {
            Meta::List(l) if l.path.is_ident("diag") => {
                let inner: Punctuated<DiagAttr, Token![,]> = Punctuated::parse_terminated.parse2(l.tokens.clone())?;
                diags.extend(inner.into_iter());
            },
            Meta::List(l) if l.path.is_ident("annot") => {
                let inner: Punctuated<AnnotAttr, Token![,]> = Punctuated::parse_terminated.parse2(l.tokens.clone())?;
                annots.push(inner.into_iter().collect());
            },

            // Ignore anything not for us
            _ => continue,
        }
    }
    DiagAttr::check_consistency(&diags)?;
    AnnotAttr::check_consistency(&annots)?;
    Ok((diags, annots))
}





/***** LIBRARY *****/
/// Defines possible `#[diag(...)]`-attributes.
pub enum DiagAttr {
    /// Defines a code
    Code(FormattedString),
    /// Defines that we're not interested in building a diag but rather in stealing it.
    Flatten(Option<Type>, Option<Expr>, Span),
    /// Defines a message
    Message(FormattedString),
    /// Defines a note
    Note(FormattedString),
    /// Defines an annotation expression
    Loc(Option<Expr>),
    /// Defines the severity of an attribute row.
    Severity(Severity),
}

// Attribute
impl DiagAttr {
    #[inline]
    pub fn has_code(attrs: &[Self]) -> Option<&FormattedString> {
        attrs.into_iter().find_map(|a| match a {
            Self::Code(fstr) => Some(fstr),
            _ => None,
        })
    }
    #[inline]
    pub fn has_flatten(attrs: &[Self]) -> Option<(&Option<Type>, &Option<Expr>, Span)> {
        attrs.into_iter().find_map(|a| match a {
            Self::Flatten(elemty, field, span) => Some((elemty, field, *span)),
            _ => None,
        })
    }
    #[inline]
    pub fn has_message(attrs: &[Self]) -> Option<&FormattedString> {
        attrs.into_iter().find_map(|a| match a {
            Self::Message(fstr) => Some(fstr),
            _ => None,
        })
    }
    #[inline]
    pub fn notes(attrs: &[Self]) -> impl Iterator<Item = &FormattedString> {
        attrs.into_iter().filter_map(|a| match a {
            Self::Note(fstr) => Some(fstr),
            _ => None,
        })
    }
    #[inline]
    pub fn has_loc(attrs: &[Self]) -> Option<&Option<Expr>> {
        attrs.into_iter().find_map(|a| match a {
            Self::Loc(expr) => Some(expr),
            _ => None,
        })
    }
    #[inline]
    pub fn has_severity(attrs: &[Self]) -> Option<Severity> {
        attrs.into_iter().find_map(|a| match a {
            Self::Severity(sev) => Some(*sev),
            _ => None,
        })
    }



    /// Checks the consistency of the attributes.
    fn check_consistency(attrs: &[Self]) -> Result<(), Error> {
        if let Some((_, _, span)) = Self::has_flatten(attrs)
            && attrs.into_iter().find(|a| !matches!(a, Self::Flatten(_, _, _))).is_some()
        {
            return Err(Error::new(span, "Cannot use `#[diag(flatten)]` with any other attribute"));
        }
        Ok(())
    }
}

// Parsing
impl DiagAttr {
    /// Does the parsing but without the check for toplevelattr
    pub fn parse_ident(ident: &Ident, input: ParseStream) -> syn::Result<Self> {
        if ident == "error" {
            Ok(Self::Severity(Severity::Error))
        } else if ident == "help" {
            Ok(Self::Severity(Severity::Help))
        } else if ident == "suggestion" {
            Ok(Self::Severity(Severity::Suggestion))
        } else if ident == "warn" || ident == "warning" {
            Ok(Self::Severity(Severity::Warning))
        } else if ident == "code" {
            // Then do the equals-value thingy
            input.parse::<Token![=]>()?;
            Ok(Self::Code(input.parse()?))
        } else if ident == "flatten" {
            // Optionally parse the chevron thingy
            let ty = if input.parse::<Token![<]>().is_ok() {
                let ty = input.parse::<Type>()?;
                input.parse::<Token![>]>()?;
                Some(ty)
            } else {
                None
            };
            // Optionally parse the equals-value thingy
            let field = if input.parse::<Token![=]>().is_ok() {
                let mut expr = input.parse::<Expr>()?;
                // Process unnamed field references
                UnnamedFieldVisitor.visit_expr_mut(&mut expr);
                Some(expr)
            } else {
                None
            };
            Ok(Self::Flatten(ty, field, ident.span()))
        } else if ident == "msg" || ident == "message" {
            // Then do the equals-value thingy
            input.parse::<Token![=]>()?;
            Ok(Self::Message(input.parse()?))
        } else if ident == "note" {
            // Then do the equals-value thingy
            input.parse::<Token![=]>()?;
            Ok(Self::Note(input.parse()?))
        } else if ident == "loc" || ident == "location" {
            // Then do the equals-value thingy
            Ok(Self::Loc(parse_loc_expr(input)?))
        } else {
            Err(Error::new(ident.span(), "Unknown struct- or variant attribute"))
        }
    }
}
impl Parse for DiagAttr {
    #[inline]
    fn parse(input: ParseStream) -> syn::Result<Self> {
        // Ignore anything that's a toplevelattr
        let ident: Ident = input.parse()?;
        Self::parse_ident(&ident, input)
    }
}



/// Defines possible `#[annot(...)]`-attributes.
pub enum AnnotAttr {
    /// Defines a message
    Message(FormattedString),
    /// Defines a replacement
    Replace(Type, Expr),
    /// Defines an annotation expression
    Loc(Expr),
    /// Defines the severity of an attribute row.
    Severity(Severity),
}

// Attribute
impl AnnotAttr {
    #[inline]
    pub fn has_message(attrs: &[AnnotAttr]) -> Option<&FormattedString> {
        attrs.into_iter().find_map(|a| match a {
            AnnotAttr::Message(fstr) => Some(fstr),
            _ => None,
        })
    }
    #[inline]
    pub fn has_replace(attrs: &[AnnotAttr]) -> Option<(&Type, &Expr)> {
        attrs.into_iter().find_map(|a| match a {
            AnnotAttr::Replace(ty, expr) => Some((ty, expr)),
            _ => None,
        })
    }
    #[inline]
    pub fn has_loc(attrs: &[AnnotAttr]) -> Option<&Expr> {
        attrs.into_iter().find_map(|a| match a {
            AnnotAttr::Loc(expr) => Some(expr),
            _ => None,
        })
    }
    #[inline]
    pub fn has_severity(attrs: &[AnnotAttr]) -> Option<Severity> {
        attrs.into_iter().find_map(|a| match a {
            AnnotAttr::Severity(sev) => Some(*sev),
            _ => None,
        })
    }



    /// Checks the consistency of the attributes.
    fn check_consistency(attrs: &[Vec<Self>]) -> Result<(), Error> {
        // Ensure all element types are the same
        let mut elemty = None;
        for attr in attrs {
            if let Some((ty, _)) = Self::has_replace(attr) {
                match &elemty {
                    Some(elemty) => {
                        if elemty != &ty {
                            return Err(Error::new(ty.span(), "Element types do not match"));
                        }
                    },
                    None => elemty = Some(ty),
                }
            }
        }
        Ok(())
    }
}

// Parsing
impl Parse for AnnotAttr {
    #[inline]
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let ident: Ident = input.parse()?;
        if ident == "error" {
            Ok(Self::Severity(Severity::Error))
        } else if ident == "help" {
            Ok(Self::Severity(Severity::Help))
        } else if ident == "suggestion" {
            Ok(Self::Severity(Severity::Suggestion))
        } else if ident == "warn" || ident == "warning" {
            Ok(Self::Severity(Severity::Warning))
        } else if ident == "repl" || ident == "replace" {
            // Then do the equals-value thingy
            input.parse::<Token![<]>()?;
            let ty: Type = input.parse()?;
            input.parse::<Token![>]>()?;
            input.parse::<Token![=]>()?;
            let mut expr = input.parse::<Expr>()?;
            UnnamedFieldVisitor.visit_expr_mut(&mut expr);
            Ok(Self::Replace(ty, expr))
        } else if ident == "msg" || ident == "message" {
            // Then do the equals-value thingy
            input.parse::<Token![=]>()?;
            Ok(Self::Message(input.parse()?))
        } else if ident == "loc" || ident == "location" {
            // Then do the equals-value thingy
            Ok(Self::Loc(parse_loc_expr(input)?.unwrap_or_else(|| {
                Expr::Path(ExprPath {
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
                })
            })))
        } else {
            Err(Error::new(ident.span(), "Unknown struct- or variant attribute"))
        }
    }
}

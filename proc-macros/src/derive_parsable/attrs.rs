//  ATTRIBUTES.rs
//    by Lut99
//
//  Description:
//!   Defines attributes recognized by `Parsable`.
//

use syn::ext::IdentExt as _;
use syn::parse::{Parse, ParseStream, Parser as _};
use syn::punctuated::Punctuated;
use syn::spanned::Spanned as _;
use syn::{Error, Ident, LitStr, Meta, Token, Type};


/***** INTERFACE *****/
/// Abstraction of any attribute.
pub trait Attribute: Parse {
    const ACCEPTS_NODE: bool;
    /// Either parses `self` from the given node attribute, or fails and we assume this isn't
    /// recognized here.
    #[inline(always)]
    fn from_node_attr(_attr: crate::derive_node::OuterAttr) -> Option<Self> { unreachable!() }
    fn check_consistency(attrs: &[Self]) -> Result<(), Error>;
}



/// Abstraction of anything functioning as a struct outer attribute.
pub trait StructAttribute: Attribute {
    fn has_as(attrs: &[Self]) -> Option<&Type>;
    fn has_expects(attrs: &[Self]) -> Option<&LitStr>;
    fn has_lit(attrs: &[Self]) -> Option<&LitStr>;
    fn has_mod(attrs: &[Self]) -> Option<&Ident>;
    fn has_sep_check(attrs: &[Self]) -> Option<&LitStr>;
    fn has_term(attrs: &[Self]) -> Option<&LitStr>;
    fn has_try_as(attrs: &[Self]) -> Option<&Type>;
    fn has_whitespace(attrs: &[Self]) -> Option<&Option<LitStr>>;
}





/***** LIBRARY FUNCTIONS *****/
/// Parses the first `#[parse(...)]`-attribute layer away.
pub fn parse_parse_attrs<A: Attribute>(attrs: &[syn::Attribute]) -> Result<Vec<A>, Error> {
    let mut res = Vec::new();
    for attr in attrs {
        match &attr.meta {
            // Lists
            Meta::List(l) if l.path.is_ident("parse") => {
                // Parse the meta as further metas
                let inner: Punctuated<A, Token![,]> = Punctuated::parse_terminated.parse2(l.tokens.clone())?;
                res.extend(inner.into_iter());
            },
            Meta::List(l) if l.path.is_ident("node") => {
                // Ignore if this attribute type doesn't do nodes
                if !A::ACCEPTS_NODE {
                    continue;
                }

                // Parse the meta as further metas
                let inner: Punctuated<crate::derive_node::OuterAttr, Token![,]> = Punctuated::parse_terminated.parse2(l.tokens.clone())?;
                res.extend(inner.into_iter().filter_map(A::from_node_attr))
            },

            // Ignore
            Meta::List(_) => continue,
            Meta::NameValue(_) => continue,
            Meta::Path(_) => continue,
        }
    }
    A::check_consistency(&res)?;
    Ok(res)
}





/***** LIBRARY *****/
/// Defines- and parses outer attributes.
pub enum OuterAttr {
    /// Parses another type, then uses from to turn A into B.
    As { other: Type },
    /// Represents a custom expects string.
    Expects { what: LitStr },
    /// Represents that the struct is a literal.
    Lit { regex: LitStr },
    /// Defines the name to use for the resulting module.
    Mod { name: Ident },
    /// Represents that we check that a token is not continued by...
    SepCheck { regex: LitStr },
    /// Represents that the struct is a terminal.
    Term { tag: LitStr },
    /// Parses another type, then uses try_from to turn A into B.
    TryAs { other: Type },
    /// Adds additional parsers accepting any whitespace.
    Whitespace { regex: Option<LitStr> },
}

// Checking
impl StructAttribute for OuterAttr {
    #[inline]
    fn has_as(attrs: &[Self]) -> Option<&Type> {
        attrs.iter().find_map(|a| match a {
            Self::As { other } => Some(other),
            _ => None,
        })
    }
    #[inline]
    fn has_expects(attrs: &[Self]) -> Option<&LitStr> {
        attrs.iter().find_map(|a| match a {
            Self::Expects { what } => Some(what),
            _ => None,
        })
    }
    #[inline]
    fn has_lit(attrs: &[Self]) -> Option<&LitStr> {
        attrs.iter().find_map(|a| match a {
            Self::Lit { regex } => Some(regex),
            _ => None,
        })
    }
    #[inline]
    fn has_mod(attrs: &[Self]) -> Option<&Ident> {
        attrs.iter().find_map(|a| match a {
            Self::Mod { name } => Some(name),
            _ => None,
        })
    }
    #[inline]
    fn has_sep_check(attrs: &[Self]) -> Option<&LitStr> {
        attrs.iter().find_map(|a| match a {
            Self::SepCheck { regex } => Some(regex),
            _ => None,
        })
    }
    #[inline]
    fn has_term(attrs: &[Self]) -> Option<&LitStr> {
        attrs.iter().find_map(|a| match a {
            Self::Term { tag } => Some(tag),
            _ => None,
        })
    }
    #[inline]
    fn has_try_as(attrs: &[Self]) -> Option<&Type> {
        attrs.iter().find_map(|a| match a {
            Self::TryAs { other } => Some(other),
            _ => None,
        })
    }
    #[inline]
    fn has_whitespace(attrs: &[Self]) -> Option<&Option<LitStr>> {
        attrs.iter().find_map(|a| match a {
            Self::Whitespace { regex } => Some(regex),
            _ => None,
        })
    }
}
impl Attribute for OuterAttr {
    const ACCEPTS_NODE: bool = true;
    fn from_node_attr(attr: crate::derive_node::OuterAttr) -> Option<Self> {
        match attr {
            crate::derive_node::OuterAttr::Lit(regex) => Some(Self::Lit { regex }),
            crate::derive_node::OuterAttr::NonTerm => None,
            crate::derive_node::OuterAttr::Term(tag) => Some(Self::Term { tag }),
        }
    }

    /// Check if the list of attributes makes sense.
    fn check_consistency(attrs: &[Self]) -> Result<(), Error> {
        if let Some(a) = Self::has_as(attrs)
            && (Self::has_term(attrs).is_some() || Self::has_lit(attrs).is_some())
        {
            return Err(Error::new(a.span(), "`as` can only be used without `term` or `sep`"));
        }
        if let Some(t) = Self::has_try_as(attrs)
            && (Self::has_term(attrs).is_some() || Self::has_lit(attrs).is_some())
        {
            return Err(Error::new(t.span(), "`try_as` can only be used without `term` or `sep`"));
        }
        if let Some(a) = Self::has_as(attrs)
            && Self::has_try_as(attrs).is_some()
        {
            return Err(Error::new(a.span(), "`as` and `try_as` are mutually exclusive"));
        }
        if let Some(lit) = Self::has_lit(attrs)
            && Self::has_term(attrs).is_some()
        {
            return Err(Error::new(lit.span(), "`lit` and `term` are mutually exclusive"));
        }
        if let Some(lit) = Self::has_sep_check(attrs)
            && Self::has_term(attrs).is_none()
        {
            return Err(Error::new(lit.span(), "`sep` can only be used with `term`"));
        }
        if let Some(md) = Self::has_mod(attrs)
            && (Self::has_term(attrs).is_some() || Self::has_lit(attrs).is_some())
        {
            return Err(Error::new(md.span(), "`mod` can only be used without `term` or `sep`"));
        }
        Ok(())
    }
}

// Parsing
impl Parse for OuterAttr {
    fn parse(input: ParseStream) -> Result<Self, Error> {
        // The stream must begin with an identifier
        let ident: Ident = Ident::parse_any(input)?;
        if ident == "as" {
            input.parse::<Token![=]>()?;
            Ok(Self::As { other: input.parse()? })
        } else if ident == "expects" || ident == "expected" {
            input.parse::<Token![=]>()?;
            Ok(Self::Expects { what: input.parse()? })
        } else if ident == "lit" || ident == "literal" {
            input.parse::<Token![=]>()?;
            Ok(Self::Lit { regex: input.parse()? })
        } else if ident == "mod" || ident == "module" {
            input.parse::<Token![=]>()?;
            Ok(Self::Mod { name: input.parse()? })
        } else if ident == "term" || ident == "terminal" {
            input.parse::<Token![=]>()?;
            Ok(Self::Term { tag: input.parse()? })
        } else if ident == "try_as" {
            input.parse::<Token![=]>()?;
            Ok(Self::TryAs { other: input.parse()? })
        } else if ident == "sep" || ident == "sep_check" {
            input.parse::<Token![=]>()?;
            Ok(Self::SepCheck { regex: input.parse()? })
        } else if ident == "whitespace" {
            let regex = if input.parse::<Token![=]>().is_ok() { Some(input.parse()?) } else { None };
            Ok(Self::Whitespace { regex })
        } else {
            Err(Error::new(ident.span(), &format!("Unknown `parse` outer attribute {:?}", ident.to_string())))
        }
    }
}



/// Defines- and parses variant attributes.
pub enum VariantAttr {
    /// Represents a custom expects string.
    Expects { what: LitStr },
    /// Represents that the struct is a literal.
    Lit { regex: LitStr },
    /// Defines the name to use for the resulting module.
    Mod { name: Ident },
    /// Represents that we check that a token is not continued by...
    SepCheck { regex: LitStr },
    /// It's to skip.
    Skip,
    /// Represents that the struct is a terminal.
    Term { tag: LitStr },
    /// Adds additional parsers accepting any whitespace.
    Whitespace { regex: Option<LitStr> },
}

// Checking
impl VariantAttr {
    #[inline]
    pub fn has_skip(attrs: &[Self]) -> bool { attrs.iter().any(|a| matches!(a, Self::Skip)) }
}
impl StructAttribute for VariantAttr {
    #[inline]
    fn has_as(_attrs: &[Self]) -> Option<&Type> { None }
    #[inline]
    fn has_expects(attrs: &[Self]) -> Option<&LitStr> {
        attrs.iter().find_map(|a| match a {
            Self::Expects { what } => Some(what),
            _ => None,
        })
    }
    #[inline]
    fn has_lit(attrs: &[Self]) -> Option<&LitStr> {
        attrs.iter().find_map(|a| match a {
            Self::Lit { regex } => Some(regex),
            _ => None,
        })
    }
    #[inline]
    fn has_mod(attrs: &[Self]) -> Option<&Ident> {
        attrs.iter().find_map(|a| match a {
            Self::Mod { name } => Some(name),
            _ => None,
        })
    }
    #[inline]
    fn has_sep_check(attrs: &[Self]) -> Option<&LitStr> {
        attrs.iter().find_map(|a| match a {
            Self::SepCheck { regex } => Some(regex),
            _ => None,
        })
    }
    #[inline]
    fn has_term(attrs: &[Self]) -> Option<&LitStr> {
        attrs.iter().find_map(|a| match a {
            Self::Term { tag } => Some(tag),
            _ => None,
        })
    }
    #[inline]
    fn has_try_as(_attrs: &[Self]) -> Option<&Type> { None }
    #[inline]
    fn has_whitespace(attrs: &[Self]) -> Option<&Option<LitStr>> {
        attrs.iter().find_map(|a| match a {
            Self::Whitespace { regex } => Some(regex),
            _ => None,
        })
    }
}
impl Attribute for VariantAttr {
    const ACCEPTS_NODE: bool = false;

    /// Check if the list of attributes makes sense.
    fn check_consistency(attrs: &[Self]) -> Result<(), Error> {
        if let Some(lit) = Self::has_lit(attrs)
            && Self::has_term(attrs).is_some()
        {
            return Err(Error::new(lit.span(), "`lit` and `term` are mutually exclusive"));
        }
        if let Some(lit) = Self::has_sep_check(attrs)
            && Self::has_term(attrs).is_none()
        {
            return Err(Error::new(lit.span(), "`sep` can only be used with `term`"));
        }
        if let Some(md) = Self::has_mod(attrs)
            && (Self::has_term(attrs).is_some() || Self::has_lit(attrs).is_some())
        {
            return Err(Error::new(md.span(), "`mod` can only be used without `term` or `sep`"));
        }
        Ok(())
    }
}

// Parsing
impl Parse for VariantAttr {
    fn parse(input: ParseStream) -> Result<Self, Error> {
        // The stream must begin with an identifier
        let ident: Ident = Ident::parse_any(input)?;
        if ident == "expects" || ident == "expected" {
            input.parse::<Token![=]>()?;
            Ok(Self::Expects { what: input.parse()? })
        } else if ident == "lit" || ident == "literal" {
            input.parse::<Token![=]>()?;
            Ok(Self::Lit { regex: input.parse()? })
        } else if ident == "mod" || ident == "module" {
            input.parse::<Token![=]>()?;
            Ok(Self::Mod { name: input.parse()? })
        } else if ident == "term" || ident == "terminal" {
            input.parse::<Token![=]>()?;
            Ok(Self::Term { tag: input.parse()? })
        } else if ident == "sep" || ident == "sep_check" {
            input.parse::<Token![=]>()?;
            Ok(Self::SepCheck { regex: input.parse()? })
        } else if ident == "skip" {
            Ok(Self::Skip)
        } else if ident == "whitespace" {
            let regex = if input.parse::<Token![=]>().is_ok() { Some(input.parse()?) } else { None };
            Ok(Self::Whitespace { regex })
        } else {
            Err(Error::new(ident.span(), &format!("Unknown `parse` variant attribute {:?}", ident.to_string())))
        }
    }
}



/// Defines- and parses field attributes.
pub enum FieldAttr {
    /// Parses another type, then uses from to turn A into B.
    As { other: Type },
    /// Skips this field, using its default implementation instead.
    Skip,
    /// Parses another type, then uses try_from to turn A into B.
    TryAs { other: Type },
}

// Checking
impl FieldAttr {
    #[inline]
    pub fn has_as(attrs: &[Self]) -> Option<&Type> {
        attrs.iter().find_map(|a| match a {
            Self::As { other } => Some(other),
            _ => None,
        })
    }
    #[inline]
    pub fn has_try_as(attrs: &[Self]) -> Option<&Type> {
        attrs.iter().find_map(|a| match a {
            Self::TryAs { other } => Some(other),
            _ => None,
        })
    }

    #[inline]
    pub fn has_skip(attrs: &[Self]) -> bool { attrs.iter().find(|a| matches!(a, Self::Skip)).is_some() }
}
impl Attribute for FieldAttr {
    const ACCEPTS_NODE: bool = false;

    /// Check if the list of attributes makes sense.
    fn check_consistency(attrs: &[Self]) -> Result<(), Error> {
        if let Some(other) = Self::has_as(attrs)
            && Self::has_try_as(attrs).is_some()
        {
            return Err(Error::new(other.span(), "`as` and `try_as` are mutually exclusive"));
        }
        Ok(())
    }
}

// Parsing
impl Parse for FieldAttr {
    fn parse(input: ParseStream) -> Result<Self, Error> {
        // The stream must begin with an identifier
        let ident: Ident = Ident::parse_any(input)?;
        if ident == "as" {
            input.parse::<Token![=]>()?;
            Ok(Self::As { other: input.parse()? })
        } else if ident == "try_as" {
            input.parse::<Token![=]>()?;
            Ok(Self::TryAs { other: input.parse()? })
        } else if ident == "skip" {
            Ok(Self::Skip)
        } else {
            Err(Error::new(ident.span(), &format!("Unknown `parse` field attribute {:?}", ident.to_string())))
        }
    }
}

//  INFO.rs
//    by Lut99
//
//  Description:
//!   Describes some generic views on variants/fields.
//

use syn::spanned::Spanned as _;
use syn::{Error, Field, Fields, Ident, Type};

use super::super::attrs::{FieldAttr, parse_parse_attrs};


/***** LIBRARY *****/
/// Defines everything we want to know about the kind of variant/struct syntax used.
#[derive(Clone, Copy)]
pub enum StructTy {
    Named,
    Unnamed,
    Unit,
}

// Conversion
impl<'a> From<&'a Fields> for StructTy {
    #[inline]
    fn from(value: &'a Fields) -> Self {
        match value {
            Fields::Named(_) => Self::Named,
            Fields::Unnamed(_) => Self::Unnamed,
            Fields::Unit => Self::Unit,
        }
    }
}



/// Defines everything we (want to) know about an individual field.
pub struct FieldInfo {
    pub name:   Ident,
    pub ty:     Type,
    pub as_ty:  Option<Type>,
    pub try_as: bool,
    pub skip:   bool,
}
impl FieldInfo {
    /// Returns the type we're actually parsing.
    #[inline]
    pub fn parsed_ty(&self) -> &Type { self.as_ty.as_ref().unwrap_or(&self.ty) }
}
impl TryFrom<(usize, Field)> for FieldInfo {
    type Error = Error;

    #[inline]
    fn try_from((i, field): (usize, Field)) -> Result<Self, Self::Error> {
        let span = field.span();
        let Field { attrs, vis: _, modifiers: _, ident, colon_token: _, ty, default: _ } = field;

        // Read attributes for this field
        let field_attrs: Vec<FieldAttr> = parse_parse_attrs(&attrs)?;
        let try_as_ty: Option<&Type> = FieldAttr::has_try_as(&field_attrs);
        let as_ty: Option<Type> = FieldAttr::has_as(&field_attrs).or(try_as_ty).cloned();
        let try_as: bool = try_as_ty.is_some();
        let skip: bool = FieldAttr::has_skip(&field_attrs);

        // Compute some names for this field
        let name: Ident = ident.unwrap_or_else(|| Ident::new(&format!("field{i}"), span));

        // Done!
        Ok(Self { name, ty, as_ty, try_as, skip })
    }
}

//  INFO.rs
//    by Lut99
//
//  Description:
//!   Describes some generic views on variants/fields.
//

use syn::spanned::Spanned as _;
use syn::{Error, Field, Fields, Ident, Type, Variant};

use super::super::attrs::{FieldAttr, VariantAttr, parse_parse_attrs};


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
    pub cut:    bool,
    pub skip:   bool,
}
impl FieldInfo {
    /// Returns a list of FieldInfos from a [`Fields`].
    pub fn from_fields(fields: Fields) -> Result<Vec<Self>, Error> {
        let mut cut: bool = false;
        let mut res = Vec::with_capacity(fields.len());
        for (i, field) in fields.into_iter().enumerate() {
            let span = field.span();
            let Field { attrs, vis: _, modifiers: _, ident, colon_token: _, ty, default: _ } = field;

            // Read attributes for this field
            let field_attrs: Vec<FieldAttr> = parse_parse_attrs(&attrs)?;
            let try_as_ty: Option<&Type> = FieldAttr::has_try_as(&field_attrs);
            let as_ty: Option<Type> = FieldAttr::has_as(&field_attrs).or(try_as_ty).cloned();
            let try_as: bool = try_as_ty.is_some();
            cut |= FieldAttr::has_cut(&field_attrs);
            let skip: bool = FieldAttr::has_skip(&field_attrs);

            // Compute some names for this field and done
            let name: Ident = ident.unwrap_or_else(|| Ident::new(&format!("field{i}"), span));
            res.push(Self { name, ty, as_ty, try_as, cut, skip });
        }
        Ok(res)
    }



    /// Returns the type we're actually parsing.
    #[inline]
    pub fn parsed_ty(&self) -> &Type { self.as_ty.as_ref().unwrap_or(&self.ty) }
}



/// Defines everything we need to know about a variant.
pub struct VariantInfo {
    /// Any attributes attached to this variant.
    pub attrs:     Vec<VariantAttr>,
    /// The name of the variant.
    pub name:      Ident,
    /// The struct type of this variant.
    pub struct_ty: StructTy,
    /// The fields of this variant.
    pub fields:    Vec<FieldInfo>,
    /// Whether this variant was skipped or not.
    pub skip:      bool,
}
impl TryFrom<Variant> for VariantInfo {
    type Error = Error;

    #[inline]
    fn try_from(var: Variant) -> Result<Self, Self::Error> {
        let Variant { attrs, ident, fields, discriminant: _ } = var;

        // Read attributes for this variant
        let attrs: Vec<VariantAttr> = parse_parse_attrs(&attrs)?;
        let struct_ty = StructTy::from(&fields);
        let fields: Vec<FieldInfo> = FieldInfo::from_fields(fields)?;
        let skip: bool = VariantAttr::has_skip(&attrs);

        // Done!
        Ok(Self { attrs, name: ident, struct_ty, fields, skip })
    }
}

//  TREE.rs
//    by Lut99
//
//  Description:
//!   Implements [`Node`] and [`NodeMut`] for [`Punctuated`].
//

use super::Punctuated;
use crate::loc::Located;
use crate::tree::Node;


/***** IMPLS *****/
impl<V: Located, P: Located> Node for Punctuated<V, P> {}

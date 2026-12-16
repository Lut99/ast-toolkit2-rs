//  TREE.rs
//    by Lut99
//
//  Description:
//!   Implements [`Node`] and [`NodeMut`] for [`PunctuatedNonEmpty`].
//

use super::PunctuatedNonEmpty;
use crate::loc::Located;
use crate::tree::Node;


/***** IMPLS *****/
impl<V: Located, P: Located> Node for PunctuatedNonEmpty<V, P> {}

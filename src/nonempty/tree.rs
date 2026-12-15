//  TREE.rs
//    by Lut99
//
//  Description:
//!   Makes the [`NonEmpty`] compatible with [`crate::tree`].
//

use super::NonEmpty;
use crate::loc::Located;
use crate::tree::Node;


/***** IMPL *****/
impl<T: Located> Node for NonEmpty<T> {}

//  TREE.rs
//    by Lut99
//
//  Description:
//!   Implements [`Node`] and [`NodeMut`] for [`Punctuated`].
//

use std::any::Any;

use super::Punctuated;
use crate::loc::Located;
use crate::tree::{Node, NodeMut};


/***** IMPLS *****/
impl<V: 'static + Located, P: 'static + Located> Node for Punctuated<V, P> {
    #[inline(always)]
    fn as_any(&self) -> &dyn Any { self as &dyn Any }
}
impl<V: 'static + Located, P: 'static + Located> NodeMut for Punctuated<V, P> {
    #[inline(always)]
    fn as_any_mut(&mut self) -> &mut dyn Any { self as &mut dyn Any }
}

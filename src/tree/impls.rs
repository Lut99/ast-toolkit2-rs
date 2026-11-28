//  IMPLEMENTATIONS.rs
//    by Lut99
//
//  Description:
//!   Implements [`Node`] and [`NodeMut`] for various [`std`] library types.
//

use std::collections::{HashMap, HashSet, VecDeque};

use super::Node;
use crate::loc::Located;


/***** IMPLS *****/
impl<T: Located> Node for Option<T> {}
impl<T: Located> Node for Vec<T> {}
impl<T: Located> Node for VecDeque<T> {}
impl<T: Located> Node for HashSet<T> {}
impl<K: Located, V: Located> Node for HashMap<K, V> {}

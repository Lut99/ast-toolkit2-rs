//  VISIT.rs
//    by Lut99
//
//  Description:
//!   Makes the [`NonEmpty`] compatible with [`crate::visit`].
//

use super::NonEmpty;
use crate::visit::{Composable as _, Initializable, Visit, VisitMut, Visitor, VisitorMut};


/***** IMPLS *****/
impl<T: 'static + Visit> Visit for NonEmpty<T> {
    #[inline]
    fn visit<V: Visitor>(&self, visitor: &mut V) -> V::Result {
        let mut res: V::Result = Initializable::init();
        for elem in self {
            res.compose_with(visitor.visit(elem));
        }
        res
    }
}
impl<T: 'static + VisitMut> VisitMut for NonEmpty<T> {
    #[inline]
    fn visit_mut<V: VisitorMut>(&mut self, visitor: &mut V) -> V::Result {
        let mut res: V::Result = Initializable::init();
        for elem in self {
            res.compose_with(visitor.visit_mut(elem));
        }
        res
    }
}

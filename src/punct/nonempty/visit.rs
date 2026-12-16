//  VISIT.rs
//    by Lut99
//
//  Description:
//!   Implements traversal functions for [`PunctuatedNonEmpty`].
//

use super::PunctuatedNonEmpty;
use crate::visit::{Composable as _, Initializable, Visit, VisitMut, Visitor, VisitorMut};


/***** IMPLS *****/
impl<V: 'static + Visit, P: 'static + Visit> Visit for PunctuatedNonEmpty<V, P> {
    #[inline]
    fn visit<VI: Visitor>(&self, visitor: &mut VI) -> VI::Result {
        let mut res: VI::Result = Initializable::init();
        for (value, punct) in self.iter() {
            res.compose_with(visitor.visit(value));
            if let Some(punct) = punct {
                res.compose_with(visitor.visit(punct));
            }
        }
        res
    }
}
impl<V: 'static + VisitMut, P: 'static + VisitMut> VisitMut for PunctuatedNonEmpty<V, P> {
    #[inline]
    fn visit_mut<VI: VisitorMut>(&mut self, visitor: &mut VI) -> VI::Result {
        let mut res: VI::Result = Initializable::init();
        for (value, punct) in self.iter_mut() {
            res.compose_with(visitor.visit_mut(value));
            if let Some(punct) = punct {
                res.compose_with(visitor.visit_mut(punct));
            }
        }
        res
    }
}

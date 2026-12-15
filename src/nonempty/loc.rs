//  LOCATED.rs
//    by Lut99
//
//  Description:
//!   Makes the [`NonEmpty`] compatible with [`crate::loc`].
//

use super::NonEmpty;
use crate::loc::{Loc, Located};


/***** IMPL *****/
impl<T: Located> Located for NonEmpty<T> {
    #[inline]
    fn loc(&self) -> Loc { self.into_iter().map(Located::loc).collect() }
}

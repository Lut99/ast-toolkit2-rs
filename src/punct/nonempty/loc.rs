//  LOC.rs
//    by Lut99
//
//  Description:
//!   Makes [`PunctuatedNonEmpty`] compatible with [`crate::loc`].
//

use super::PunctuatedNonEmpty;
use crate::loc::{Loc, Located};


/***** IMPLEMENTATIONS *****/
impl<'s, V: Located, P: Located> Located for PunctuatedNonEmpty<V, P> {
    #[inline]
    fn loc(&self) -> Loc {
        // Get the loc for the first element
        let mut iter = self.into_iter();
        // SAFETY: Always yields, since the list is non-empty.
        let (value, punct) = unsafe { iter.next().unwrap_unchecked() };
        let mut loc = value.loc();
        if let Some(punct) = punct {
            loc.extend(punct.loc());
        }

        // Add the result
        for (value, punct) in iter {
            // The value is always loc'd first
            loc.extend(value.loc());
            // Then, if there is punct, we add it
            if let Some(punct) = punct {
                loc.extend(punct.loc());
            }
        }
        loc
    }
}

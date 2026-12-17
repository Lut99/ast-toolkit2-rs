//  UTILS.rs
//    by Lut99
//
//  Description:
//!   Yet another file, this time with utility functions called by macros.
//

use super::super::error::Needed;
use crate::loc::Loc;


/***** LIBRARY *****/
/// "Combines" two not-enough errors.
///
/// The first one can be optional, even. If it;s [`None`], it's just overwritten.
///
/// # Arguments
/// - `lhs`: The existing `NotEnough` to merge into. Note that we use an abstraction for
///   interface efficiency.
/// - `rhs`: The new `NotEnough` to merge in `lhs`.
pub fn merge_not_enough(lhs: &mut Option<(Needed, Loc)>, rhs: (Needed, Loc)) {
    match lhs {
        // We get the largest of any to incentivize implementations to give a complete-as-
        // possible pictures when giving more input
        // Also, note that we take the `loc` from `rhs`, but it shouldn't matter since they're all
        // pointing to the end of the impl.
        Some(lhs) => match (&mut lhs.0, rhs.0) {
            // Handle unknowns
            (Needed::Unknown, _) | (_, Needed::Unknown) => {
                lhs.0 = Needed::Unknown;
                lhs.1 = rhs.1;
            },

            // Handle bounded LHS
            (Needed::Bounded(lmin, lmax), Needed::Bounded(rmin, rmax)) => {
                *lmin = (*lmin).max(rmin);
                *lmax = (*lmax).max(rmax);
                lhs.1 = rhs.1;
            },
            (Needed::Bounded(lmin, _), Needed::AtLeast(rmin)) => {
                lhs.0 = Needed::AtLeast((*lmin).max(rmin));
                lhs.1 = rhs.1;
            },
            // Handle atleast lhs
            (Needed::AtLeast(lmin), Needed::Bounded(rmin, _)) => {
                *lmin = (*lmin).max(rmin);
                lhs.1 = rhs.1;
            },
            (Needed::AtLeast(lmin), Needed::AtLeast(rmin)) => {
                *lmin = (*lmin).max(rmin);
                lhs.1 = rhs.1;
            },
        },
        None => *lhs = Some(rhs),
    }
}

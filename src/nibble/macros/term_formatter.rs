//  TERM FORMATTER.rs
//    by Lut99
//
//  Description:
//!   Contributes [`TermFormatter`].
//

use std::fmt::{Display, Formatter, Result as FResult};


/***** LIBRARY *****/
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TermFormatter(pub &'static str);

// Fmt
impl Display for TermFormatter {
    #[inline(always)]
    fn fmt(&self, f: &mut Formatter<'_>) -> FResult { write!(f, "{:?}", self.0) }
}

//  NONEMPTY.rs
//    by Lut99
//
//  Description:
//!   Contributes the [`nonempty!()`] constructor macro.
//


/***** LIBRARY *****/
/// Helper macro for conveniently constructing `NonEmpty` vectors.
///
/// # Syntax
/// The syntax is:
/// ```plain
/// $first:expr $(, $next:expr)* $(,)?
/// ```
/// Verbosely:
/// - Give a first element, as an expression;
/// - Then, give any additional elements by prefix them with commas.
/// - Optionally, close with a trailing comma.
///
/// # Examples
/// ```ignore
/// use ast_toolkit2::nonempty::{NonEmpty, nonempty};
///
/// assert_eq!(nonempty!["Hello, world!"], NonEmpty::new("Hello, world!"));
///
/// let mut res = NonEmpty::new("Hello, world!");
/// res.push("Goodbye, world!");
/// assert_eq!(nonempty!["Hello, world!", "Goodbye, world!"], res);
///
/// // Obviously, this is impossible:
/// // nonempty![];
/// ```
#[macro_export]
macro_rules! nonempty {
    /* Private helper */
    // Counts the remaining elements
    [__count($i:expr $(,$rem:expr)*)] => { 1 + ::ast_toolkit2::nonempty::nonempty!(__count($($rem),*)) };
    [__count()] => { 0 };

    /* Public interface */
    [$first:expr $(, $next:expr)* $(,)?] => {
        {
            let mut res = ::ast_toolkit2::nonempty::NonEmpty::with_capacity(::ast_toolkit2::nonempty::nonempty!(__count($($next),*)), $first);
            $(::ast_toolkit2::nonempty::NonEmpty::push(&mut res, $next);)*
            res
        }
    };
}

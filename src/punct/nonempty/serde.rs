//  SERDE.rs
//    by Lut99
//
//  Description:
//!   Makes the [`NonEmpty`] compatible with [`serde`].
//

use std::fmt::{Formatter, Result as FResult};
use std::marker::PhantomData;

use serde::Deserialize;
use serde::de::{Deserializer, Error, SeqAccess, Visitor};

use super::PunctuatedNonEmpty;


/***** IMPL *****/
impl<'de, V: Deserialize<'de>, P: Deserialize<'de>> Deserialize<'de> for PunctuatedNonEmpty<V, P> {
    #[inline(always)]
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct NonEmptyVisitor<V, P>(PhantomData<(V, P)>);
        impl<'de, V: Deserialize<'de>, P: Deserialize<'de>> Visitor<'de> for NonEmptyVisitor<V, P> {
            type Value = PunctuatedNonEmpty<V, P>;

            #[inline(always)]
            fn expecting(&self, f: &mut Formatter) -> FResult { write!(f, "a non-empty punctuated list") }

            #[inline]
            fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
            where
                A: SeqAccess<'de>,
            {
                // Get the first value
                let first = seq.next_element()?.ok_or_else(|| Error::custom("Expected at least one element"))?;
                let size_hint: Option<usize> = seq.size_hint();
                let mut res = PunctuatedNonEmpty::with_capacity(size_hint.map(|s| (1 + s) / 2).unwrap_or(0), first);

                // See if there's punctuation to parse
                while let Some(p) = seq.next_element::<P>()? {
                    // Store it
                    res.push_punct(p);

                    // Now parse a value
                    if let Some(v) = seq.next_element::<V>()? {
                        // SAFETY: We just pushed punct, this is safe
                        unsafe { res.push_value_unchecked(v) };
                    } else {
                        break;
                    }
                }
                Ok(res)
            }
        }

        deserializer.deserialize_seq(NonEmptyVisitor(PhantomData))
    }
}

//  SERDE.rs
//    by Lut99
//
//  Description:
//!   Makes the [`NonEmpty`] compatible with [`serde`].
//

use std::fmt::{Formatter, Result as FResult};
use std::marker::PhantomData;

use serde::de::{Deserializer, Error, SeqAccess, Visitor};
use serde::ser::{SerializeSeq as _, Serializer};
use serde::{Deserialize, Serialize};

use super::NonEmpty;


/***** IMPL *****/
impl<T: Serialize> Serialize for NonEmpty<T> {
    #[inline]
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut seq = serializer.serialize_seq(Some(self.len()))?;
        for elem in &self.0 {
            seq.serialize_element(elem)?;
        }
        seq.end()
    }
}
impl<'de, T: Deserialize<'de>> Deserialize<'de> for NonEmpty<T> {
    #[inline(always)]
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct NonEmptyVisitor<T>(PhantomData<T>);
        impl<'de, T: Deserialize<'de>> Visitor<'de> for NonEmptyVisitor<T> {
            type Value = NonEmpty<T>;

            #[inline(always)]
            fn expecting(&self, f: &mut Formatter) -> FResult { write!(f, "a non-empty list") }

            #[inline]
            fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
            where
                A: SeqAccess<'de>,
            {
                // Parse the first and start building ourselves with it
                let first = seq.next_element()?.ok_or_else(|| Error::custom("Expected at least one element"))?;
                let size_hint = seq.size_hint();
                let mut res = NonEmpty::with_capacity(size_hint.unwrap_or(0), first);

                // Parse the rest
                while let Some(next) = seq.next_element()? {
                    res.push(next);
                }
                Ok(res)
            }
        }

        deserializer.deserialize_seq(NonEmptyVisitor(PhantomData))
    }
}

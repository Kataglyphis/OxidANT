//! What the settings make of a number outside its range and of a name they do not know.

use std::ops::RangeInclusive;

use serde::de::value::{Error, StringDeserializer};
use serde::de::IntoDeserializer;
use serde::{Deserialize, Deserializer};

/// `value` in its range, a non-finite one at `fallback`.
pub(crate) fn within(value: f32, fallback: f32, range: &RangeInclusive<f32>) -> f32 {
    let finite = if value.is_finite() { value } else { fallback };
    finite.clamp(*range.start(), *range.end())
}

/// A choice by its name in a file; one that only a newer build has is the default.
pub(crate) fn known<'de, D, T>(file: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de> + Default,
{
    let name: StringDeserializer<Error> = String::deserialize(file)?.into_deserializer();
    Ok(T::deserialize(name).unwrap_or_default())
}

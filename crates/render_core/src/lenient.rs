//! What the settings make of a name they do not know.

use serde::de::value::{Error, StringDeserializer};
use serde::de::IntoDeserializer;
use serde::{Deserialize, Deserializer};

/// A choice by its name in a file; one that only a newer build has is the default.
pub(crate) fn known<'de, D, T>(file: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de> + Default,
{
    let name: StringDeserializer<Error> = String::deserialize(file)?.into_deserializer();
    Ok(T::deserialize(name).unwrap_or_default())
}

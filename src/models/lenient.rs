use serde::de::{Error, Visitor};
use serde::{Deserialize, Deserializer};
use std::fmt;
use std::marker::PhantomData;
use std::str::FromStr;

pub fn u64<'de, D>(deserializer: D) -> Result<u64, D::Error>
where
    D: Deserializer<'de>,
{
    lenient(deserializer)
}

pub fn opt_u32<'de, D>(deserializer: D) -> Result<Option<u32>, D::Error>
where
    D: Deserializer<'de>,
{
    Option::<Lenient<u32>>::deserialize(deserializer).map(|value| value.map(|inner| inner.0))
}

pub fn opt_u64<'de, D>(deserializer: D) -> Result<Option<u64>, D::Error>
where
    D: Deserializer<'de>,
{
    Option::<Lenient<u64>>::deserialize(deserializer).map(|value| value.map(|inner| inner.0))
}

#[derive(Deserialize)]
#[serde(bound = "T: TryFrom<u64> + FromStr")]
struct Lenient<T>(#[serde(deserialize_with = "lenient")] T);

fn lenient<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: TryFrom<u64> + FromStr,
{
    struct IntVisitor<T>(PhantomData<T>);

    impl<'de, T> Visitor<'de> for IntVisitor<T>
    where
        T: TryFrom<u64> + FromStr,
    {
        type Value = T;

        fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
            formatter.write_str("an integer")
        }

        fn visit_u64<E>(self, value: u64) -> Result<Self::Value, E>
        where
            E: Error,
        {
            parse::<T, E>(value)
        }

        fn visit_i64<E>(self, value: i64) -> Result<Self::Value, E>
        where
            E: Error,
        {
            parse::<T, E>(value)
        }

        fn visit_f64<E>(self, value: f64) -> Result<Self::Value, E>
        where
            E: Error,
        {
            if value.fract() != 0.0 {
                return Err(E::custom(format!("expected an integer, got {value}")));
            }
            parse::<T, E>(value as i64)
        }

        fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
        where
            E: Error,
        {
            parse::<T, E>(value.trim())
        }
    }

    deserializer.deserialize_any(IntVisitor(PhantomData))
}

fn parse<T, E>(value: impl ToString) -> Result<T, E>
where
    T: TryFrom<u64> + FromStr,
    E: Error,
{
    let text = value.to_string();
    text.parse::<T>()
        .map_err(|_| E::custom(format!("expected an integer, got {text}")))
}

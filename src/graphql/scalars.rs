use std::fmt::{self, Display};
use std::ops::Mul;

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use time::OffsetDateTime;
use time::format_description::well_known::Iso8601;

#[derive(Clone, Copy)]
pub struct Date(time::Date);

impl Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl Serialize for Date {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&self.0.to_string())
    }
}

impl<'de> Deserialize<'de> for Date {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let date = String::deserialize(deserializer)?;

        time::Date::parse(&date, &Iso8601::DATE)
            .map(Self)
            .map_err(serde::de::Error::custom)
    }
}

#[derive(Clone, Copy)]
pub struct DateTime(pub OffsetDateTime);

impl Display for DateTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl Serialize for DateTime {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        time::serde::rfc3339::serialize(&self.0, serializer)
    }
}

impl<'de> Deserialize<'de> for DateTime {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        time::serde::rfc3339::deserialize(deserializer).map(Self)
    }
}

#[derive(Clone, Deserialize, PartialEq, Serialize)]
#[serde(try_from = "String")]
pub struct Money(f64, String);

impl Money {
    pub fn zero() -> Self {
        Money(0.0, "USD".to_owned())
    }
}

impl Display for Money {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:.2} {}", self.0, self.1)
    }
}

impl Mul<u64> for Money {
    type Output = Self;

    fn mul(self, rhs: u64) -> Self::Output {
        Money(self.0 * rhs as f64, self.1)
    }
}

impl TryFrom<String> for Money {
    type Error = String;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        let mut value_parts = value.splitn(2, ' ');
        let amount = value_parts
            .next()
            .ok_or("No amount provided")?
            .parse()
            .map_err(|_| "Could not parse amount")?;
        let currency = value_parts.next().unwrap_or("USD").to_owned();

        Ok(Money(amount, currency))
    }
}

#[derive(Serialize)]
pub struct Upload;

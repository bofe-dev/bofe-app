use std::fmt::Display;
use std::ops::Mul;

use serde::{Deserialize, Serialize};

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

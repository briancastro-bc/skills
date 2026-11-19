// Illustrative example (Rust). Adapt to your language idioms.
// Assumes std plus the `uuid` (feature "v4") and `thiserror` crates.
// Value object: validated on construction, immutable, compared by value and type.
use thiserror::Error;
use uuid::Uuid;

// --- shared kernel (shared/domain): error categories with stable codes.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum DomainError {
    #[error("{code}: {message}")]
    InvalidArgument { code: &'static str, message: String },
    #[error("{code}: {message}")]
    NotFound { code: &'static str, message: String },
    #[error("{code}: {message}")]
    Conflict { code: &'static str, message: String },
    #[error("{code}: {message}")]
    Forbidden { code: &'static str, message: String },
}

// --- value object: price in minor units (cents) to avoid floating-point money.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OfferPrice(i64);

impl OfferPrice {
    pub fn new(cents: i64) -> Result<Self, DomainError> {
        if cents < 0 {
            return Err(DomainError::InvalidArgument {
                code: "OFFER_PRICE_INVALID",
                message: format!("Invalid offer price: {cents}"),
            });
        }
        Ok(Self(cents)) // invalid VOs never exist
    }

    pub fn from_raw(raw: &str) -> Result<Self, DomainError> {
        let cents = raw.trim().parse::<i64>().map_err(|_| DomainError::InvalidArgument {
            code: "OFFER_PRICE_INVALID",
            message: format!("Invalid offer price: {raw}"),
        })?;
        Self::new(cents)
    }

    pub fn value(&self) -> i64 {
        self.0
    }

    pub fn is_greater_than_or_equal(&self, other: &Self) -> bool {
        self >= other
    }
}

// --- typed id: one newtype per aggregate; an OfferId never equals another aggregate's id.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct OfferId(Uuid);

impl OfferId {
    pub fn random() -> Self {
        Self(Uuid::new_v4())
    }

    pub fn parse(raw: &str) -> Result<Self, DomainError> {
        Uuid::parse_str(raw).map(Self).map_err(|_| DomainError::InvalidArgument {
            code: "OFFER_ID_INVALID",
            message: format!("Invalid offer id: {raw}"),
        })
    }

    pub fn value(&self) -> Uuid {
        self.0
    }
}

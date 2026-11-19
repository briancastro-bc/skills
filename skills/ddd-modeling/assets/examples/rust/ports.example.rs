// Illustrative example (Rust). Adapt to your language idioms.
// Assumes std plus the `uuid` and `thiserror` crates; Appointment and AppointmentId come from the domain.
// Ports are traits: write port in domain, read port and ACL ports in application.
// Adapters (e.g. `postgres_appointment_repository.rs`) implement them in infrastructure.
// Use `async fn` in traits (or `async-trait`) when your I/O is async.
use thiserror::Error;
use uuid::Uuid;

use crate::booking::appointment::domain::{Appointment, AppointmentId};

/// Adapter failure (I/O, connection). Not a business rule; the edge maps it to a server error.
#[derive(Debug, Error)]
#[error("repository failure: {0}")]
pub struct RepositoryError(pub String);

// --- domain: write side (aggregates + VOs, None when missing)
pub trait AppointmentRepository {
    fn save(&self, appointment: &Appointment) -> Result<(), RepositoryError>;
    fn find_by_id(&self, id: AppointmentId) -> Result<Option<Appointment>, RepositoryError>;
}

// --- application/query: read side (DTOs, never aggregates or untyped data)
pub struct AppointmentListItemDto {
    pub id: String,
    pub start_at: String,
    pub status: String,
}

pub struct PageRequest {
    pub cursor: Option<String>,
    pub limit: u32,
}

pub struct Paginated<T> {
    pub items: Vec<T>,
    pub next_cursor: Option<String>,
}

pub trait AppointmentQueryRepository {
    fn find_by_client(&self, client_id: Uuid, page: PageRequest) -> Result<Paginated<AppointmentListItemDto>, RepositoryError>;
}

// --- application/ports: ACL to another context
pub trait OfferAvailabilityChecker {
    fn is_bookable(&self, offer_id: Uuid) -> Result<bool, RepositoryError>;
}

// --- application: what a transaction can touch
pub trait AppointmentRepositoryScope {
    fn appointment_repository(&self) -> &dyn AppointmentRepository;
}

// Illustrative example (Rust). Adapt to your language idioms.
// Assumes std plus the `uuid` and `thiserror` crates; types come from the domain and ports examples.
// Command use case: load, call behavior and save inside the transaction; publish after commit.
use std::time::SystemTime;

use thiserror::Error;
use uuid::Uuid;

use crate::booking::appointment::domain::{AppointmentEvent, AppointmentId};
use crate::booking::appointment::ports::{AppointmentRepositoryScope, RepositoryError};
use crate::shared::domain::DomainError;

// --- command + DTO
pub struct CancelAppointmentCommand {
    pub appointment_id: Uuid,
    pub requested_by: Uuid,
}

pub struct CancelAppointmentResultDto {
    pub appointment_id: Uuid,
}

// --- application errors: domain categories pass through unchanged.
#[derive(Debug, Error)]
pub enum AppError {
    #[error(transparent)]
    Domain(#[from] DomainError),
    #[error(transparent)]
    Repository(#[from] RepositoryError),
}

// --- shared application ports
pub trait UnitOfWork<S: ?Sized> {
    /// Runs `work` in one transaction: commit on Ok, roll back on Err.
    fn with_transaction<T, F>(&self, work: F) -> Result<T, AppError>
    where
        F: FnOnce(&S) -> Result<T, AppError>;
}

pub trait EventBus<E> {
    fn publish(&self, events: Vec<E>);
}

// --- handler
pub struct CancelAppointmentHandler<U, B> {
    uow: U,
    event_bus: B,
}

impl<U, B> CancelAppointmentHandler<U, B>
where
    U: UnitOfWork<dyn AppointmentRepositoryScope>,
    B: EventBus<AppointmentEvent>,
{
    pub fn new(uow: U, event_bus: B) -> Self {
        Self { uow, event_bus }
    }

    pub fn handle(&self, command: CancelAppointmentCommand) -> Result<CancelAppointmentResultDto, AppError> {
        let id = AppointmentId::from_uuid(command.appointment_id);
        let mut appointment = self.uow.with_transaction(|scope| {
            let repository = scope.appointment_repository();
            let mut found = repository.find_by_id(id)?.ok_or(DomainError::NotFound {
                code: "APPOINTMENT_NOT_FOUND",
                message: "Appointment not found".into(),
            })?;
            found.cancel(SystemTime::now())?; // rule lives in the aggregate; inject a clock port in real code
            repository.save(&found)?;
            Ok(found)
        })?;

        self.event_bus.publish(appointment.pull_events()); // only after commit
        Ok(CancelAppointmentResultDto { appointment_id: command.appointment_id })
    }
}

// --- tests (outline)
// Arrange: in-memory repository + fake UnitOfWork (runs the closure with a scope) + spy EventBus.
// when the appointment is pending, cancels it and publishes AppointmentEvent::Canceled
// when the appointment does not exist, returns DomainError::NotFound and publishes nothing
// when the transaction fails, publishes nothing

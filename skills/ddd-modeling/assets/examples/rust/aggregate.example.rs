// Illustrative example (Rust). Adapt to your language idioms.
// Assumes std plus the `uuid` (feature "v4") crate; DomainError comes from the shared kernel.
// Aggregate root: behavior in the language of the domain; no setters.
use std::time::SystemTime;

use uuid::Uuid;

use crate::shared::domain::DomainError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AppointmentId(Uuid);

impl AppointmentId {
    pub fn random() -> Self {
        Self(Uuid::new_v4())
    }
    pub fn from_uuid(id: Uuid) -> Self {
        Self(id)
    }
    pub fn value(&self) -> Uuid {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppointmentStatus {
    Pending,
    Completed,
    Canceled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimeRange {
    start: SystemTime,
    end: SystemTime,
}

impl TimeRange {
    pub fn new(start: SystemTime, end: SystemTime) -> Result<Self, DomainError> {
        if end <= start {
            return Err(DomainError::InvalidArgument {
                code: "TIME_RANGE_INVALID",
                message: "Time range must end after it starts".into(),
            });
        }
        Ok(Self { start, end })
    }
    pub fn starts_before(&self, instant: SystemTime) -> bool {
        self.start < instant
    }
}

// Domain events: past tense, immutable, serializable data only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppointmentEvent {
    Booked { aggregate_id: Uuid, occurred_at: SystemTime },
    Canceled { aggregate_id: Uuid, occurred_at: SystemTime },
}

pub struct AppointmentPrimitives {
    pub id: Uuid,
    pub resource_id: Uuid,
    pub client_id: Uuid,
    pub start_at: SystemTime,
    pub end_at: SystemTime,
    pub status: AppointmentStatus,
}

#[derive(Debug)]
pub struct Appointment {
    id: AppointmentId,
    resource_id: Uuid, // prefer a typed id from the owning context
    client_id: Uuid,
    slot: TimeRange,
    status: AppointmentStatus,
    events: Vec<AppointmentEvent>,
}

impl Appointment {
    /// Creation: enforce creation-only invariants and record the creation event.
    pub fn book(resource_id: Uuid, client_id: Uuid, slot: TimeRange, now: SystemTime) -> Result<Self, DomainError> {
        if slot.starts_before(now) {
            return Err(DomainError::InvalidArgument {
                code: "APPOINTMENT_IN_PAST",
                message: "Appointment cannot start in the past".into(),
            });
        }
        let id = AppointmentId::random();
        let mut appointment = Self { id, resource_id, client_id, slot, status: AppointmentStatus::Pending, events: Vec::new() };
        appointment.record(AppointmentEvent::Booked { aggregate_id: id.value(), occurred_at: now });
        Ok(appointment)
    }

    /// Rehydration: no time-dependent or creation-only checks.
    pub fn from_primitives(p: AppointmentPrimitives) -> Self {
        Self {
            id: AppointmentId::from_uuid(p.id),
            resource_id: p.resource_id,
            client_id: p.client_id,
            slot: TimeRange { start: p.start_at, end: p.end_at },
            status: p.status,
            events: Vec::new(),
        }
    }

    pub fn cancel(&mut self, now: SystemTime) -> Result<(), DomainError> {
        match self.status {
            AppointmentStatus::Canceled => Ok(()), // idempotent
            AppointmentStatus::Completed => Err(DomainError::Conflict {
                code: "APPOINTMENT_COMPLETED",
                message: "Completed appointment cannot be canceled".into(),
            }),
            AppointmentStatus::Pending => {
                self.status = AppointmentStatus::Canceled;
                self.record(AppointmentEvent::Canceled { aggregate_id: self.id.value(), occurred_at: now });
                Ok(())
            }
        }
    }

    pub fn id(&self) -> AppointmentId {
        self.id
    }

    /// Hands recorded events to the caller and clears them; publish only after commit.
    pub fn pull_events(&mut self) -> Vec<AppointmentEvent> {
        std::mem::take(&mut self.events)
    }

    pub fn to_primitives(&self) -> AppointmentPrimitives {
        AppointmentPrimitives {
            id: self.id.value(),
            resource_id: self.resource_id,
            client_id: self.client_id,
            start_at: self.slot.start,
            end_at: self.slot.end,
            status: self.status,
        }
    }

    fn record(&mut self, event: AppointmentEvent) {
        self.events.push(event);
    }
}

// Illustrative example (TypeScript). Adapt to your language idioms.
// 'shared-kernel/...' stands for your shared kernel module; adjust import paths.
// Aggregate root: behavior in the language of the domain; no setters.
import { AggregateRoot } from 'shared-kernel/domain/aggregate-root';
import { ConflictError } from 'shared-kernel/domain/error/conflict-error';
import { InvalidArgumentError } from 'shared-kernel/domain/error/invalid-argument-error';

import { AppointmentId } from './value-object/appointment-id';
import { TimeRange } from './value-object/time-range';
import { AppointmentStatus, AppointmentStatuses } from './value-object/appointment-status';
import { AppointmentBookedEvent } from './event/appointment-booked.event';
import { AppointmentCanceledEvent } from './event/appointment-canceled.event';

export interface AppointmentPrimitives {
    id: string;
    resourceId: string;
    clientId: string;
    startAt: Date;
    endAt: Date;
    status: string;
}

export class Appointment extends AggregateRoot<AppointmentPrimitives> {
    private constructor(
        private readonly id: AppointmentId,
        private readonly resourceId: string, // prefer a typed id from the owning context
        private readonly clientId: string,
        private readonly slot: TimeRange,
        private status: AppointmentStatus,
    ) {
        super();
    }

    /** Creation: enforce creation-only invariants and record the creation event. */
    static book(params: { resourceId: string; clientId: string; slot: TimeRange; now: Date }): Appointment {
        if (params.slot.startsBefore(params.now)) {
            throw new InvalidArgumentError('Appointment cannot start in the past', 'APPOINTMENT_IN_PAST');
        }
        const appointment = new Appointment(
            AppointmentId.random(),
            params.resourceId,
            params.clientId,
            params.slot,
            AppointmentStatus.pending(),
        );
        appointment.record(new AppointmentBookedEvent({ aggregateId: appointment.id.value }));
        return appointment;
    }

    /** Rehydration: no time-dependent or creation-only checks. */
    static fromPrimitives(p: AppointmentPrimitives): Appointment {
        return new Appointment(
            new AppointmentId(p.id),
            p.resourceId,
            p.clientId,
            new TimeRange(p.startAt, p.endAt),
            new AppointmentStatus(p.status as AppointmentStatuses),
        );
    }

    cancel(): void {
        if (this.status.isCanceled()) return; // idempotent
        if (this.status.isCompleted()) {
            throw new ConflictError('Completed appointment cannot be canceled', 'APPOINTMENT_COMPLETED');
        }
        this.status = AppointmentStatus.canceled();
        this.record(new AppointmentCanceledEvent({ aggregateId: this.id.value }));
    }

    toPrimitives(): AppointmentPrimitives {
        return {
            id: this.id.value,
            resourceId: this.resourceId,
            clientId: this.clientId,
            startAt: this.slot.start,
            endAt: this.slot.end,
            status: this.status.value,
        };
    }
}

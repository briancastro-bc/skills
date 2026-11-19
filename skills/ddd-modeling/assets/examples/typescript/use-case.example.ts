// Illustrative example (TypeScript). Adapt to your language idioms.
// 'shared-kernel/...' stands for your shared kernel module; adjust import paths.
// Command use case. Files: command.ts, dto.ts, handler.ts, handler.spec.ts in
// <context>/<aggregate>/application/command/<use-case>/

// --- command.ts
import { Command } from 'shared-kernel/domain/command';
export class CancelAppointmentCommand implements Command {
    constructor(readonly appointmentId: string, readonly requestedBy: string) {}
}

// --- dto.ts
export interface CancelAppointmentResultDto {
    appointmentId: string;
}

// --- handler.ts
import { CommandClass } from 'shared-kernel/domain/command';
import { CommandHandler } from 'shared-kernel/domain/command-handler';
import { EventBus } from 'shared-kernel/domain/event-bus';
import { UnitOfWork } from 'shared-kernel/application/unit-of-work';
import { NotFoundError } from 'shared-kernel/domain/error/not-found-error';
import { AppointmentId } from '../../../domain/value-object/appointment-id';
import { AppointmentRepositoryScope } from '../../appointment.repository-scope';

export class CancelAppointmentCommandHandler
    implements CommandHandler<CancelAppointmentCommand, CancelAppointmentResultDto>
{
    constructor(
        private readonly uow: UnitOfWork<AppointmentRepositoryScope>,
        private readonly eventBus: EventBus,
    ) {}

    subscribedTo(): CommandClass {
        return CancelAppointmentCommand;
    }

    async handle(command: CancelAppointmentCommand): Promise<CancelAppointmentResultDto> {
        const appointment = await this.uow.withTransaction(async (scope) => {
            const repository = scope.getAppointmentRepository();
            const found = await repository.findById(new AppointmentId(command.appointmentId));
            if (!found) throw new NotFoundError('Appointment not found', 'APPOINTMENT_NOT_FOUND');

            found.cancel(); // rule lives in the aggregate
            await repository.save(found);
            return found;
        });

        await this.eventBus.publish(appointment.pullEvents()); // only after commit
        return { appointmentId: command.appointmentId };
    }
}

// --- handler.spec.ts (outline)
// Arrange: in-memory repository + fake UoW (runs fn with a scope) + spy EventBus.
// it('when the appointment is pending, cancels it and publishes AppointmentCanceled')
// it('when the appointment does not exist, throws NotFoundError and publishes nothing')
// it('when the transaction fails, publishes nothing')

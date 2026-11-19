// Illustrative example (TypeScript). Adapt to your language idioms.
// 'shared-kernel/...' stands for your shared kernel module; adjust import paths.
// Ports: write port in domain, read port and ACL ports in application.

// --- domain/appointment.repository.ts (write side: aggregates + VOs, null when missing)
import { Appointment } from './appointment';
import { AppointmentId } from './value-object/appointment-id';
export interface AppointmentRepository {
    save(appointment: Appointment): Promise<void>;
    findById(id: AppointmentId): Promise<Appointment | null>;
}

// --- application/query/appointment-query.repository.ts (read side: DTOs, never aggregates/any)
import { Paginated } from 'shared-kernel/domain/paginated';
export interface AppointmentListItemDto {
    id: string;
    startAt: string;
    status: string;
}
export interface AppointmentQueryRepository {
    findByClient(clientId: string, page: { cursor?: string; limit: number }): Promise<Paginated<AppointmentListItemDto>>;
}

// --- application/ports/offer-availability-checker.ts (ACL to another context)
export interface OfferAvailabilityChecker {
    isBookable(offerId: string): Promise<boolean>;
}

// --- application/appointment.repository-scope.ts (what a transaction can touch)
export interface AppointmentRepositoryScope {
    getAppointmentRepository(): AppointmentRepository;
}

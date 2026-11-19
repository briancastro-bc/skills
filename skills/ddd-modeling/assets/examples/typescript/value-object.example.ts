// Illustrative example (TypeScript). Adapt to your language idioms.
// 'shared-kernel/...' stands for your shared kernel module; adjust import paths.
// Value object: replace the name, the primitive type and the rule.
import { BaseValueObject } from 'shared-kernel/domain/base-value-object';
import { InvalidArgumentError } from 'shared-kernel/domain/error/invalid-argument-error';

export class OfferPrice extends BaseValueObject<number> {
    constructor(value: number) {
        OfferPrice.ensureIsValid(value); // validate before super: invalid VOs never exist
        super(value);
    }

    static fromRaw(raw: string | number): OfferPrice {
        return new OfferPrice(Number(raw));
    }

    isGreaterThanOrEqual(other: OfferPrice): boolean {
        return this.value >= other.value;
    }

    private static ensureIsValid(value: number): void {
        if (!Number.isFinite(value) || value < 0) {
            throw new InvalidArgumentError(`Invalid offer price: ${value}`, 'OFFER_PRICE_INVALID');
        }
    }
}

// Typed id: one per aggregate, in the context's shared domain or the aggregate's domain.
// export class OfferId extends Uuid {}
// Usage: OfferId.random() returns OfferId because Uuid.random is typed with `this: new (v: string) => T`.

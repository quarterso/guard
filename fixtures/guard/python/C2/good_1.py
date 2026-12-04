from decimal import ROUND_HALF_EVEN, Decimal


def card_fee(amount: Decimal) -> Decimal:
    return (amount * Decimal("0.029")).quantize(Decimal("0.01"), rounding=ROUND_HALF_EVEN)

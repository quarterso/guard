from decimal import Decimal


def to_usd(amount):
    rate = Decimal("1.1")
    return amount * rate

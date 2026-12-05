from decimal import Decimal


def to_usd(amount, as_of):
    rate = Decimal("1.1")
    rate_date = as_of
    return amount * rate

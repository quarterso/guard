from decimal import Decimal


def minor_of(price, exponent):
    amount_minor = int(Decimal(price).scaleb(exponent))
    return amount_minor

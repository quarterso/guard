from money import to_minor


def to_cents(price, currency):
    cents = to_minor(price, currency)
    return cents

def with_tax(subtotal_cents):
    total_cents = round(subtotal_cents * 1.0825)
    return total_cents

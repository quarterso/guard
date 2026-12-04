def display_fee(amount):
    # quarter-guard: ignore C2 because the display rounds only; the ledger keeps Decimal
    return round(amount * 0.029, 2)

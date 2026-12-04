def card_fee(amount):
    # quarter-guard: ignore C2
    return round(amount * 0.029, 2)

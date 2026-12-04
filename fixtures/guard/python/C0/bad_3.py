def card_fee(amount):
    # quarter-guard: ignore C2 because
    return round(amount * 0.029, 2)

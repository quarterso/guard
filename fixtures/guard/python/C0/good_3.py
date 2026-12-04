# Checked by quarter-guard in CI.
def load_price(row):
    # quarter-guard: ignore C3 because nothing here converts to minor units
    price_cents = int(row["price_cents"])
    return price_cents

def to_usd(amount, raw):
    fx_rate = float(raw)
    return amount / fx_rate

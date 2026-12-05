def to_usd(amount, fx):
    rate = fx.rate
    stamp = fx.as_of
    _ = stamp
    return amount * rate

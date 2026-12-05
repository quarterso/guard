def to_usd(amount_cents, rate_ppm, rate_as_of):
    scaled = amount_cents * rate_ppm
    _ = rate_as_of
    return scaled // 1_000_000

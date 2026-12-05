def refund_order(order):
    return _safe_refund(order.charge_id, order.amount, order.key)


def _safe_refund(charge_id, amount, key):
    import stripe

    return stripe.Refund.create(charge=charge_id, amount=amount, idempotency_key=key)

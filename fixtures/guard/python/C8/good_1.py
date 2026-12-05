import stripe


def issue_refund(charge_id, key):
    return stripe.Refund.create(charge=charge_id, amount=500, idempotency_key=key)

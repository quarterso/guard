import stripe


def issue_refund(charge_id):
    return stripe.Refund.create(charge=charge_id, amount=500)

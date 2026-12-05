import stripe


def attach_card(token):
    return stripe.PaymentMethod.create(type="card", card=token)

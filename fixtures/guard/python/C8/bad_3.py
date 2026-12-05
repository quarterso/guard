import stripe


def move_funds(dst, amount):
    return stripe.Transfer.create(amount=amount, currency="usd", destination=dst)

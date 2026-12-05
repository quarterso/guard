import stripe


def make_customer(email):
    return stripe.Customer.create(email=email)

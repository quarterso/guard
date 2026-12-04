def charge(client, total, currency):
    return client.charge(amount_cents=total * 100, currency=currency)

def make_charge(client, row):
    return client.charge(customer=row["customer"], amount=float(row["price"]))

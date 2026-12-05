# A payout row from a Stripe report, turned into a net figure.
def net_payout(row):
    amount = float(row["amount"])
    fee = float(row["fee"])
    return amount - fee

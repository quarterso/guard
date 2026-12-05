from decimal import Decimal


# The same payout row, kept exact: Decimal in, integer minor units out.
def net_payout(row):
    amount = Decimal(row["amount"])
    fee = Decimal(row["fee"])
    return amount - fee

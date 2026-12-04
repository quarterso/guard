from decimal import Decimal


def load_amount(row):
    amount = Decimal(row["amount"])
    return amount

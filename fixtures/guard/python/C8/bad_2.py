def send_payout(account_id, amount, client):
    return client.payouts.create(destination=account_id, amount=amount)

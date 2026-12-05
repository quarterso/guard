export async function sendPayout(accountId, amount, client) {
  return client.payouts.create({ destination: accountId, amount });
}

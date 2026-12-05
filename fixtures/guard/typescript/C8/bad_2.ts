export async function sendPayout(accountId: string, amount: number): Promise<unknown> {
  return stripe.payouts.create({ destination: accountId, amount });
}

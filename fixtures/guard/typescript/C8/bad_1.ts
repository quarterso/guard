export async function issueRefund(chargeId: string): Promise<unknown> {
  return stripe.refunds.create({ charge: chargeId, amount: 500 });
}

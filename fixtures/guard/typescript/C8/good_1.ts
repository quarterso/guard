export async function issueRefund(chargeId: string, key: string): Promise<unknown> {
  return stripe.refunds.create({ charge: chargeId, amount: 500 }, { idempotencyKey: key });
}

export async function refundOrder(order: { chargeId: string; amount: number; key: string }): Promise<unknown> {
  return safeRefund(order.chargeId, order.amount, order.key);
}

async function safeRefund(chargeId: string, amount: number, key: string): Promise<unknown> {
  return stripe.refunds.create({ charge: chargeId, amount }, { idempotencyKey: key });
}

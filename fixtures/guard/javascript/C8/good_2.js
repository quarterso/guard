export async function refundOrder(order) {
  return safeRefund(order.chargeId, order.amount, order.key);
}

async function safeRefund(chargeId, amount, key) {
  return stripe.refunds.create({ charge: chargeId, amount }, { idempotencyKey: key });
}

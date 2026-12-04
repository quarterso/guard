export function chargeBody(total, currency) {
  return { amountCents: total * 100, currency };
}

export function loadAmount(row) {
  const amountCents = parseInt(row.amount_cents, 10);
  return amountCents;
}

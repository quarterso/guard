export function loadAmount(row: Record<string, string>): number {
  const amountCents: number = Number.parseInt(row.amount_cents, 10);
  return amountCents;
}

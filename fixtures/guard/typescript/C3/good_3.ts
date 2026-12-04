export function lineTotal(lineCents: number, qty: number): number {
  const totalCents = lineCents * qty;
  return totalCents;
}

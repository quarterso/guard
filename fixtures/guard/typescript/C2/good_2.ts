export function withTax(subtotalCents: number): number {
  const totalCents = Math.round(subtotalCents * 1.0825);
  return totalCents;
}

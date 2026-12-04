export function withTax(subtotalCents) {
  const totalCents = Math.round(subtotalCents * 1.0825);
  return totalCents;
}

export function lineTotal(unitPrice: number, qty: number): number {
  const price = Math.round(unitPrice * qty * 100) / 100;
  return price;
}

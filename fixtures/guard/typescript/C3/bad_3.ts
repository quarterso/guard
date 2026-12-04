export function unitAmountFor(price: number): number {
  const unitAmountCents = price * 100;
  return unitAmountCents;
}

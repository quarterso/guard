export function toCents(price: string): number {
  const cents: number = Math.round(parseFloat(price) * 100);
  return cents;
}

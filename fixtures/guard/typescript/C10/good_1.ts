export function splitBill(total: number, count: number): { base: number; rem: number } {
  const base = Math.floor(total / count);
  const rem = total % count;
  return { base, rem };
}

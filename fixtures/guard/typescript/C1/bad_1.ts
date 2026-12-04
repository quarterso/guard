export function loadTotal(row: Record<string, string>): number {
  const total: number = parseFloat(row.amount);
  return total;
}

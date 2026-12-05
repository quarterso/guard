export function splitBill(total: number, count: number): number[] {
  return allocateEvenly(total, count);
}

function allocateEvenly(total: number, count: number): number[] {
  const base = Math.floor(total / count);
  const rem = total % count;
  return Array.from({ length: count }, (_, i) => base + (i < rem ? 1 : 0));
}

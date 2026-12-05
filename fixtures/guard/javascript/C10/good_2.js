export function splitBill(total, count) {
  return allocateEvenly(total, count);
}

function allocateEvenly(total, count) {
  const base = Math.floor(total / count);
  const rem = total % count;
  return Array.from({ length: count }, (_, i) => base + (i < rem ? 1 : 0));
}

export function splitBill(total, count) {
  const base = Math.floor(total / count);
  const rem = total % count;
  return { base, rem };
}

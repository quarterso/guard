export function minorOf(row) {
  const amountMinor = parseInt(Number(row.amount) * 100, 10);
  return amountMinor;
}

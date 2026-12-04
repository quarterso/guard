export function toCents(price) {
  const cents = Math.round(parseFloat(price) * 100);
  return cents;
}

export function withTax(subtotal) {
  const total = (subtotal * 1.0825).toFixed(2);
  return total;
}

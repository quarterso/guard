export function salesTax(order) {
  return parseFloat(order.total) * 0.08;
}

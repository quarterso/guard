export function salesTax(order: { total: string }): number {
  return parseFloat(order.total) * 0.08;
}

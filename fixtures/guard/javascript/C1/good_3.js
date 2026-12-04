import Decimal from "decimal.js";

export function loadTotal(row) {
  const total = new Decimal(row.total);
  return total;
}

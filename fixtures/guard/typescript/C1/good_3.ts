import Big from "big.js";

export function loadTotal(row: Record<string, string>): Big {
  const total = new Big(row.total);
  return total;
}

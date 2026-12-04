import Decimal from "decimal.js";

export function cardFee(amount: Decimal): Decimal {
  return amount.times("0.029").toDecimalPlaces(2, Decimal.ROUND_HALF_EVEN);
}

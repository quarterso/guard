import { toMinor } from "./money.js";

export function toCents(price, currency) {
  const cents = toMinor(price, currency);
  return cents;
}

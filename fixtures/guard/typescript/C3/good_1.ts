import { toMinor } from "./money";

export function toCents(price: string, currency: string): number {
  const cents = toMinor(price, currency);
  return cents;
}

export function toUsd(amount: bigint, rate: bigint, rateDate: string): bigint {
  if (!rateDate) throw new Error("rate needs a date");
  return amount * rate;
}

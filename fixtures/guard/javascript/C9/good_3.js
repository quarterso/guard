export function toUsd(amount, rate, rateDate) {
  if (!rateDate) throw new Error("rate needs a date");
  return amount * rate;
}

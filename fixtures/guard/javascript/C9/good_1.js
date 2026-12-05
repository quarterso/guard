export function toUsd(amount, fx) {
  const rate = fx.rate;
  const rateDate = fx.asOf;
  return rateDate ? amount * rate : amount;
}

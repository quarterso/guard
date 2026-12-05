interface Fx {
  rate: number;
  asOf: string;
}

export function toUsd(amount: number, fx: Fx): number {
  const rate = fx.rate;
  const rateDate = fx.asOf;
  return rateDate ? amount * rate : amount;
}

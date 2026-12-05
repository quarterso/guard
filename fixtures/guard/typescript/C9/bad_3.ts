export function toUsd(amount: bigint, rate: bigint): bigint {
  return amount * rate;
}

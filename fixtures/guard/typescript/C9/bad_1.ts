export function toUsd(amount: number): number {
  const rate = 0.92;
  return amount * rate;
}

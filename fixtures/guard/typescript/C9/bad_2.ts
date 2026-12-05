export function toUsd(amount: number, raw: string): number {
  const fxRate = parseFloat(raw);
  return amount / fxRate;
}

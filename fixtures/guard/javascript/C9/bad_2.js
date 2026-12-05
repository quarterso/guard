export function toUsd(amount, raw) {
  const fxRate = parseFloat(raw);
  return amount / fxRate;
}

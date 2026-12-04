export function displayFee(amount: number): number {
  // quarter-guard: ignore C2 because the display rounds only; the ledger keeps minor units
  return Math.round(amount * 0.029 * 100) / 100;
}

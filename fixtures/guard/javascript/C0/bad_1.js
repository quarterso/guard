export function cardFee(amount) {
  // quarter-guard: ignore C2
  return Math.round(amount * 0.029 * 100) / 100;
}

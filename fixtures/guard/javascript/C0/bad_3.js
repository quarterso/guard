export function cardFee(amount) {
  // quarter-guard: ignore C2 because
  return Math.round(amount * 0.029 * 100) / 100;
}

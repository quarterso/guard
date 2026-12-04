export function cardFee(amount) {
  const fee = Math.round(amount * 0.029 * 100) / 100;
  return fee;
}

export function cardFee(amount: number): number {
  const fee: number = Math.round(amount * 0.029 * 100) / 100;
  return fee;
}

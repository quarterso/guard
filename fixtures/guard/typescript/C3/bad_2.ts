export function minorOf(form: { amount: string }): number {
  const amountMinor = Math.round(Number(form.amount) * 100);
  return amountMinor;
}

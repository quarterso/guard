export function starterPlan(): { amount: number; currency: string } {
  const amount: number = 1999; // minor units: 19.99 USD
  return { amount, currency: "usd" };
}

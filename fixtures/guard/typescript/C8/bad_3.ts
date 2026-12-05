export async function capturePayment(amount: number, customer: string): Promise<unknown> {
  return stripe.paymentIntents.create({ amount, currency: "usd", customer });
}

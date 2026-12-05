export async function attachCard(token: string): Promise<unknown> {
  return stripe.paymentMethods.create({ type: "card", card: token });
}

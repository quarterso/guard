export async function attachCard(token) {
  return stripe.paymentMethods.create({ type: "card", card: token });
}

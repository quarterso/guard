export async function moveFunds(dst, amount) {
  return stripe.transfers.create({ amount, currency: "usd", destination: dst });
}

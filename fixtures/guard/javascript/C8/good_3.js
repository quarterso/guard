export async function makeCustomer(email) {
  return stripe.customers.create({ email });
}

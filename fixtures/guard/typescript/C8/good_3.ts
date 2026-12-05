export async function makeCustomer(email: string): Promise<unknown> {
  return stripe.customers.create({ email });
}

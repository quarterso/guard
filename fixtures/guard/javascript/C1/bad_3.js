export function chargeFor(customer, form) {
  return { customer, amount: Number(form.price) };
}

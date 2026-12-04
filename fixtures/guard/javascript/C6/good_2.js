export async function handleStripeEvent(event) {
  if (await alreadyProcessed(event)) return;
  if (event.type === "invoice.paid") {
    await grantAccess(event.data.object.customer);
  }
}

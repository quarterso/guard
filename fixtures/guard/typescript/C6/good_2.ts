import Stripe from "stripe";

export async function handleEvent(event: Stripe.Event): Promise<void> {
  if (await alreadyProcessed(event)) return;
  if (event.type === "invoice.paid") {
    await grantAccess(event.data.object);
  }
}

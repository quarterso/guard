import Stripe from "stripe";

export async function handleEvent(event: Stripe.Event): Promise<void> {
  switch (event.type) {
    case "checkout.session.completed":
      await fulfil(event.data.object);
      break;
    case "customer.subscription.deleted":
      await revoke(event.data.object.id);
      break;
  }
}

import type { Request, Response } from "express";
import Stripe from "stripe";

export async function stripeWebhook(req: Request, res: Response): Promise<void> {
  const event: Stripe.Event = stripe.webhooks.constructEvent(req.body, req.header("stripe-signature") ?? "", secret);
  if (await seen(event.id)) {
    res.sendStatus(200);
    return;
  }
  if (event.type === "invoice.paid") {
    await grantAccess(event.data.object);
  }
  await markSeen(event.id);
  res.sendStatus(200);
}

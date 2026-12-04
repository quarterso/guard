import type { Request, Response } from "express";
import Stripe from "stripe";

export function stripeWebhook(req: Request, res: Response): void {
  const event: Stripe.Event = stripe.webhooks.constructEvent(req.body, req.header("stripe-signature") ?? "", secret);
  if (event.type === "invoice.paid") {
    grantAccess(event.data.object);
  }
  res.sendStatus(200);
}

import type { Request, Response } from "express";

export async function webhook(req: Request, res: Response): Promise<void> {
  verifyWebhookSignature(req.body, req.header("x-signature") ?? "", secret);
  const event = JSON.parse(req.body);
  if (await seen(event.id)) {
    res.sendStatus(200);
    return;
  }
  if (event.type === "payment_intent.succeeded") {
    await recordPayment(event.data.object);
  }
  await markSeen(event.id);
  res.sendStatus(200);
}

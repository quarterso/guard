import type { Request, Response } from "express";

export async function paymentEvents(req: Request, res: Response): Promise<void> {
  const event = req.body as { id: string; type: string; data: { object: unknown } };
  if (await seen(event.id)) {
    res.sendStatus(200);
    return;
  }
  if (event.type === "charge.refunded") {
    await recordRefund(event.data.object);
  }
  await markSeen(event.id);
  res.sendStatus(200);
}

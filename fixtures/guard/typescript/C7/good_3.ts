import type { Request, Response } from "express";

export async function saveSettings(req: Request, res: Response): Promise<void> {
  const config = JSON.parse(req.body);
  await store(config);
  res.sendStatus(204);
}

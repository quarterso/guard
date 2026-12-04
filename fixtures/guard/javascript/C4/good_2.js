import { z } from "zod";

export const Refund = z.object({
  chargeId: z.string(),
  amount: z.number().int(),
  currency: z.string().length(3),
});

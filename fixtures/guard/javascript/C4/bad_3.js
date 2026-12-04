import { z } from "zod";

export const Refund = z.object({
  chargeId: z.string(),
  refundAmount: z.number(),
});

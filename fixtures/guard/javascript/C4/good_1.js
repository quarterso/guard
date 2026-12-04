import { Schema } from "mongoose";

export const InvoiceSchema = new Schema({
  customer: String,
  amountCents: Number,
  currency: String,
});

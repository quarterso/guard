import { Schema } from "mongoose";

export const InvoiceSchema = new Schema({
  customer: String,
  amount: Number,
});

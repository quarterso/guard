import type { Money } from "./money";

export type Order = {
  id: string;
  total: Money;
};

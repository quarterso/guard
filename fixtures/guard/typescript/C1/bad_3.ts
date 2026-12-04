interface LineItem {
  amount: number;
  currency: string;
}

export function lineFor(input: { price: string }): LineItem {
  return { amount: Number(input.price), currency: "usd" };
}

type Item = { type: string };

export function countRefunds(items: Item[]): number {
  return items.filter((item) => item.type === "refund").length;
}

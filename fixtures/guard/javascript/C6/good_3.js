export function countRefunds(items) {
  return items.filter((item) => item.type === "refund").length;
}

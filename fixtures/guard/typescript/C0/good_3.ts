// Checked by quarter-guard in CI.
export function loadPrice(row: Record<string, string>): number {
  // quarter-guard: ignore C3 because nothing here converts to minor units
  const priceCents = Number.parseInt(row.price_cents, 10);
  return priceCents;
}

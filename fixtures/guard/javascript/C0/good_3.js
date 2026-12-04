// Checked by quarter-guard in CI.
export function loadPrice(row) {
  // quarter-guard: ignore C3 because nothing here converts to minor units
  const priceCents = parseInt(row.price_cents, 10);
  return priceCents;
}

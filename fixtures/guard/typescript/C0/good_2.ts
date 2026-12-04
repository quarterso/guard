export function load(raw: string): number {
  const total = parseFloat(raw); // quarter-guard: ignore C1 because this is a chart value, never stored
  return total;
}

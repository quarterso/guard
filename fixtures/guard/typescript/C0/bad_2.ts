export function load(raw: string): number {
  const total = parseFloat(raw); // quarter-guard: ignore C1
  return total;
}

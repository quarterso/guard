export function load(raw) {
  const total = parseFloat(raw); // quarter-guard: ignore C1
  return total;
}

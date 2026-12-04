export function retryAfter(attempt: number): Date {
  const d = new Date();
  d.setDate(d.getDate() + attempt);
  return d;
}

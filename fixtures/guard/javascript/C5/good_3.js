export function retryAfter(attempt) {
  const d = new Date();
  d.setDate(d.getDate() + attempt);
  return d;
}

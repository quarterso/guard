export function nextBusinessDay(date: Date, holidays: Set<string>): Date {
  const d = new Date(date);
  do {
    d.setUTCDate(d.getUTCDate() + 1);
  } while (d.getUTCDay() === 0 || d.getUTCDay() === 6 || holidays.has(d.toISOString().slice(0, 10)));
  return d;
}

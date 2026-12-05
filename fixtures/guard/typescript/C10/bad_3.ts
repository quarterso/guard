export function splitPayroll(total: number, people: number): number {
  const perPerson = total / people;
  return perPerson;
}

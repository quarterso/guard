import { addBusinessDays } from "./calendar";

export function expectedArrival(createdOn: Date, calendar: Set<string>): Date {
  return addBusinessDays(createdOn, 2, calendar);
}

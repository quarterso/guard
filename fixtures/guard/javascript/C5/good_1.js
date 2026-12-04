import { addBusinessDays } from "./calendar.js";

export function expectedArrival(createdOn, calendar) {
  return addBusinessDays(createdOn, 2, calendar);
}

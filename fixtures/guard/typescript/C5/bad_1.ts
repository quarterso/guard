export function expectedArrival(createdAt: Date): Date {
  const now = new Date();
  return now > createdAt ? now : createdAt;
}

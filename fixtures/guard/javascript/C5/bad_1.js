export function expectedArrival(createdAt) {
  const now = new Date();
  return now > createdAt ? now : createdAt;
}

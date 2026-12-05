export function toUsd(amountCents, ratePpm, rateAsOf) {
  const scaled = amountCents * ratePpm;
  void rateAsOf;
  return Math.floor(scaled / 1000000);
}

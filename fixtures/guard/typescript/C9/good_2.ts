export function toUsd(amountCents: bigint, ratePpm: bigint, rateAsOf: string): bigint {
  const scaled = amountCents * ratePpm;
  void rateAsOf;
  return scaled / 1000000n;
}

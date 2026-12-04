export async function POST(request) {
  const event = await request.json();
  if (await seen(event.id)) return new Response(null, { status: 200 });
  if (event.type === "charge.refunded") {
    await recordRefund(event.data.object);
  }
  await markSeen(event.id);
  return new Response(null, { status: 200 });
}

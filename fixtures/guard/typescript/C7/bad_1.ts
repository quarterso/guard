import Stripe from "stripe";

export async function POST(req: Request): Promise<Response> {
  const event = (await req.json()) as Stripe.Event;
  if (await seen(event.id)) return new Response(null, { status: 200 });
  if (event.type === "invoice.paid") {
    await grantAccess(event.data.object);
  }
  await markSeen(event.id);
  return new Response(null, { status: 200 });
}

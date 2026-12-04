app.post("/webhook", express.text({ type: "*/*" }), async (req, res) => {
  const event = JSON.parse(req.body);
  if (await seen(event.id)) return res.sendStatus(200);
  if (event.type === "invoice.paid") {
    await grantAccess(event.data.object.customer);
  }
  await markSeen(event.id);
  res.sendStatus(200);
});

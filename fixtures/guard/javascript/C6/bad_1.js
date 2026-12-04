import express from "express";

app.post("/webhook", express.raw({ type: "application/json" }), (req, res) => {
  const event = stripe.webhooks.constructEvent(req.body, req.headers["stripe-signature"], secret);
  if (event.type === "invoice.paid") {
    grantAccess(event.data.object.customer);
  }
  res.sendStatus(200);
});

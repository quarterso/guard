export async function onPaypalEvent(event) {
  if (event.event_type === "PAYMENT.CAPTURE.COMPLETED") {
    await recordCapture(event.resource);
  }
}

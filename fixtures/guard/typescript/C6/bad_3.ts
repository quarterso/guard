type PaypalEvent = { id: string; event_type: string; resource: unknown };

export const onPaypalEvent = async (event: PaypalEvent): Promise<void> => {
  if (event.event_type === "PAYMENT.CAPTURE.COMPLETED") {
    await recordCapture(event.resource);
  }
};

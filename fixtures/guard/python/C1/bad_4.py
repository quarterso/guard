def fee_payload(raw_fee):
    return {"fee": float(raw_fee), "kind": "card"}

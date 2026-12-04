def summarise(rows):
    refunds = 0
    for row in rows:
        if row["type"] == "refund":
            refunds += 1
    return refunds

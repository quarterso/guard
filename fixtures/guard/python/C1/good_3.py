def split(row):
    tax_rate = 0.0825
    ratio = float(row["share"])
    return tax_rate, ratio

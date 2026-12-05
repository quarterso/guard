def split_bill(total, count):
    base, rem = divmod(total, count)
    shares = [base] * count
    for i in range(rem):
        shares[i] += 1
    return shares

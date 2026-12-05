def split_bill(total, count):
    return allocate_evenly(total, count)


def allocate_evenly(total, count):
    base, rem = divmod(total, count)
    return [base + (1 if i < rem else 0) for i in range(count)]

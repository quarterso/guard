def split_bill(total, count):
    per = total // count
    rem = total % count
    return per, rem

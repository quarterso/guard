def average(rows, count):
    return sum(r.weight for r in rows) / float(count)

# Defect 1b (C5 false positive): stepping one business day backward is fine.
# timedelta(days=-1) MUST NOT fire; on cff44a4 it wrongly fires because the value
# is a unary_operator node, not the integer literal 1.
from datetime import timedelta


def business_day_shift():
    return timedelta(days=-1)

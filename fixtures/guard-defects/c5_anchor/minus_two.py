# Defect 1b anchor: a two-day jump is NOT a single business-day step, so the C5
# day-count exemption must not widen to cover it. timedelta(days=-2) MUST still
# fire. This already fires on cff44a4 and must keep firing after the fix.
from datetime import timedelta


def business_day_walk(steps):
    cursor = steps
    while steps > 0:
        cursor = cursor + timedelta(days=-2)
        steps = steps - 1
    return cursor

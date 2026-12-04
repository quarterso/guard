# Defect 1a (C5 false negative): datetime.date.today() in a qualifying function.
# MUST fire C5; missed on cff44a4 because the object `datetime.date` is itself an
# attribute, not a bare identifier.
import datetime


def arrival_cutoff():
    return datetime.date.today()

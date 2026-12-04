# Defect 1a (C5 false negative): a qualifying business-date function that reads
# the clock through the double-dotted datetime.datetime.now(). This MUST fire C5
# but the detector only matches a plain `datetime.now()` (object is an identifier),
# so on cff44a4 it is silently missed.
import datetime


def settlement_date():
    return datetime.datetime.now()

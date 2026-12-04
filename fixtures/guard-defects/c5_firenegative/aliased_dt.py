# Defect 1a (C5 false negative): aliased import `datetime as dt`, then
# dt.datetime.now() in a qualifying function. MUST fire C5; missed on cff44a4.
import datetime as dt


def settlement_window():
    return dt.datetime.now()

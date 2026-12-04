from datetime import datetime, timezone


def arrival_cutoff():
    return datetime.now(timezone.utc)

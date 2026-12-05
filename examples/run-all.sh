#!/bin/sh
# Runs every example job. CI calls this.
set -eu
for job in "$(dirname "$0")"/*/run.sh; do
  echo "# $job"
  sh "$job"
done

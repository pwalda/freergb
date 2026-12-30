#!/usr/bin/env bash
# The Store package's version for version $1 (X.Y.Z or X.Y.Z-beta.N). The Store wants four
# numbers, the first not 0 and the last 0, so: X+1 . Y . Z*100+N . 0, where a full release
# counts as N=99 to come after its betas. 0.1.0-beta.3 -> 1.1.3.0, 0.1.0 -> 1.1.99.0.
set -euo pipefail
if [[ ! "$1" =~ ^([0-9]+)\.([0-9]+)\.([0-9]+)(-beta\.([0-9]+))?$ ]]; then
    echo "no Store version for '$1': expected X.Y.Z or X.Y.Z-beta.N" >&2
    exit 1
fi
n=${BASH_REMATCH[5]:-99}
if [ -n "${BASH_REMATCH[4]}" ] && [ "$n" -ge 99 ]; then
    echo "beta $n does not fit before the release (99)" >&2
    exit 1
fi
echo "$((BASH_REMATCH[1] + 1)).${BASH_REMATCH[2]}.$((BASH_REMATCH[3] * 100 + n)).0"

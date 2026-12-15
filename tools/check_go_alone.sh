#!/usr/bin/env bash
# Run the standalone-module checks of tools/gate.sh by hand.
set -euo pipefail
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
tmp=$(mktemp -d)
git archive --format=tar HEAD go | tar -xf - -C "$tmp"
cd "$tmp/go"
unset RICEMATH_REPO_TESTS
export CGO_ENABLED=0
test "$(go list -m)" = ricemath.com/sequences
go build ./...
go vet ./...
go test -count=1 -v ./... | grep -c SKIP || true
go mod tidy -diff
echo ALONE OK

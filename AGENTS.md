# `blood-fix` — Agent & Contributor Guide

FIX 4.2/4.4/FIXT.1.1 SOH parser, order/execution codecs, and session state machine (`caps: []`). (Verified on Blood `0.0.28`.)

## 1. Fast Orientation
```sh
blood map .                  # Package modules & public symbols
blood show blood_fix.Error  # Inspect typed error / core definitions
```

## 2. File Map
- `types.blood` — FIX message types, tags, sides, order types, and typed `Error` variants
- `codec.blood` — Strict SOH framing, `BodyLength` and `CheckSum` (tag 10) validation
- `session.blood` — Deterministic sequence-number, heartbeat, and resend-request state machine
- `fix_tests.blood / bench_tests.blood` — Wire roundtrip, malformed-frame, fuzz, and benchmark suites

## 3. Hard Invariants
- Strict `caps: []` and zero floats.
- Fail closed on tag ordering (`8`, `9`, `35`, trailing `10`), checksum mismatch, duplicate tags, or embedded SOH.
- Keep `bench_*` functions strictly in `bench_tests.blood` and `blood lint` at `0` findings.

## 4. Mandatory Verification Gate
```sh
blood check --all-errors && blood lint
blood test && blood test --release --engine native
blood test --release --guard=underflow && blood test --release --asan
blood test --fuzz 5s
blood-mutants --repo . --diff origin/main --fail-under 90
```

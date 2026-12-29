# Contributing to `blood-fix`

`blood-fix` is a zero-capability (`caps: []`) FIX 4.2 / 4.4 / FIXT.1.1 wire codec and deterministic session sequence state machine written in Blood.

## Non-Negotiable Invariants

- **`caps: []` stays empty:** Pure wire codec and session state machine with zero `.Net`, `.Fs`, `.Clock`, or `.Process` host capabilities and zero production `needs {}` services.
- **Zero floating-point arithmetic:** All prices and quantities use exact scaled fixed-point integer `Decimal` (`mantissa: i64, scale: u8`, `scale <= 18`).
- **Strict fail-closed wire framing:** Enforce exact envelope order (`8=BeginString`, `9=BodyLength`, `35=MsgType`, trailing `10=CheckSum`), `MAX_FIX_BYTES = 65_536`, `MAX_FIX_FIELDS = 256`, duplicate-tag rejection, printable ASCII value validation, and zero trailing garbage. Never trap on arbitrary or truncated bytes.
- **Keep benchmarks in `bench_tests.blood`:** So downstream `caps: []` consumers pass `blood check`.

## Local Verification

```sh
blood check --all-errors
blood lint
blood test
blood test --release --engine native
blood test --release --guard=underflow
blood test --release --asan
blood test --fuzz 5s
blood bench --samples 10 --min-ms 150
blood-mutants --repo . --workers 4 --fail-under 85
```

Contributions are dual-licensed under **`MIT OR Apache-2.0`**.

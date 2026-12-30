# `blood-fix`

> **Experimental / Pre-Alpha — Unaudited:** Built on pre-alpha `anomalyco/blood` (`v0.0.26`). Implements a strict **FIX 4.2 / 4.4 / FIXT.1.1** `SOH`-delimited wire codec, exact integer fixed-point `Decimal`, typed core trading/session messages, and a deterministic session sequence state machine. Not audited for production trading or order-routing systems; repeating groups and raw binary `Length`/`Data` fields are intentionally out of scope in `v0.1.0`.

**`blood-fix`** is a zero-capability (`caps: []`), zero-float FIX protocol wire codec and deterministic session sequence state machine written in [Blood](https://github.com/anomalyco/blood).

## Verification & Performance Scorecard

| Axis | Verified Status (`Blood 0.0.26 #26b18274`, Apple M4 Max) |
| :--- | :--- |
| **Capability Isolation** | `caps: []` · zero production `needs {}` host services · zero floating-point arithmetic |
| **Checks & Sanitizers** | `blood check --all-errors` · `0` lint findings (`{"lexicon": true}`) · **7/7** VM & `-O3` native · `--guard=underflow` · `--asan` |
| **Timed VM Fuzzing** | `blood test --fuzz 5s` — **0 failures** (**428** cases, **24** corpus, **1,476** edges) |
| **Mutation Testing** | [`blood-mutants`](https://github.com/jackrdye/blood-mutants) unfiltered: **98.68%** (**300/304** killed, **0 unviable**, **0 timeouts**) |
| **Native `-O3` Speed** | `decode_new_order_single`: **271.6 ns** (vs. Rust `-O3` owned `String` 319.2 ns — **1.18x faster**, Python 11,120.4 ns — **40.9x faster than Python**) — see [bench/compare](bench/compare/README.md) |

## Features (`v0.1.0`)

- **Zero host capabilities (`caps: []`) & zero floats:** Pure deterministic codec and session engine declaring `caps: []` with zero production `needs {}` services and exact fixed-point `Decimal` (`mantissa: i64, scale: u8`, `scale <= 18`, full `i64::MIN..=i64::MAX` range).
- **Strict fail-closed FIX `SOH` (`0x01`) framing (`codec.blood`):**
  - Enforces exact envelope ordering: `8=BeginString` (`FIX.4.2`, `FIX.4.4`, `FIXT.1.1`) first, `9=BodyLength` second, `35=MsgType` third, and `10=CheckSum` (3-digit zero-padded mod-256 sum of all preceding bytes) last.
  - Enforces `MAX_FIX_BYTES = 65_536` and `MAX_FIX_FIELDS = 256` on both decode and encode.
  - Rejects duplicate tags (O(1) stack `[u64; 16]` bitset for tags `< 1024` + fallback scan for custom tags `>= 1024`), tag `0` / leading-zero / non-digit tags, empty values, control bytes (`< 0x20`, `0x7F`), non-ASCII bytes (`>= 0x80`), prefix truncations, and trailing garbage.
- **Typed domain messages:** Strict version-aware encoders and decoders for `NewOrderSingle` (`35=D`, enforcing `21=HandlInst` on FIX 4.2), `ExecutionReport` (`35=8`, enforcing `20=ExecTransType` and `150=1`/`2` on FIX 4.2 vs. `150=F` and `38=OrderQty` on FIX 4.4), `OrderCancelRequest` (`35=F`, enforcing `38=OrderQty` on FIX 4.2), `Heartbeat` (`35=0`), and `Logon` (`35=A`, enforcing `1137=DefaultApplVerID` under `FIXT.1.1`).
- **Deterministic session state machine (`session.blood`):** Pure `SessionState` tracking `next_in_seq` and `next_out_seq`, classifying inbound sequences into `InSeqAction` (`Accept`, `IgnorePossDup`, `RequestResend { begin_seq, end_seq }`, `FatalSequenceTooLow`), plus `SequenceReset` (`GapFill`/reset) handling and saturating `next_outbound_seq()`.

## Install

```sh
blood pkg add github:blood-finance/blood-fix@v0.1.0 --name blood_fix
```

## Verification & Benchmarks

Verified on Apple M4 Max (`macos-arm64`, Blood `0.0.26` `#26b18274`; benchmark timings vary with CPU model and machine load):

```sh
blood check --all-errors
blood lint
blood test
blood test --release --engine native
blood test --release --guard=underflow
blood test --release --asan
blood test --fuzz 5s
blood bench --samples 10 --min-ms 150
./bench/compare/run.sh
```

| Benchmark | Sampled Median (`-O3`, `--samples 10 --min-ms 150`) | Peak RSS | Notes |
| :--- | ---: | ---: | :--- |
| `blood_fix.bench_decode_new_order_single` | **272.1 ns/iter** | 1.7 MiB | Full 172B FIX 4.4 `NewOrderSingle` (`35=D`) wire decode (~3.68M msgs/sec) |
| `blood_fix.bench_roundtrip_new_order_single` | **412.6 ns/iter** | 1.7 MiB | Full FIX 4.4 `NewOrderSingle` encode + decode roundtrip (~2.42M roundtrips/sec) |

See [bench/compare/README.md](bench/compare/README.md) for the reproducible Rust `-O3` and Python stdlib comparison harness and fairness caveats.

## Contributing & Security

See [CONTRIBUTING.md](CONTRIBUTING.md) and [SECURITY.md](SECURITY.md).

## License

Dual-licensed under **`MIT OR Apache-2.0`** ([LICENSE-MIT](LICENSE-MIT) / [LICENSE-APACHE](LICENSE-APACHE)).

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img src="assets/banner-dark.svg" alt="blood-fix — FIX 4.2 / 4.4 / FIXT.1.1 SOH parser, order codecs & session state machine" width="100%" />
  </picture>
</div>

<p align="center">
  <strong>FIX 4.2 / 4.4 / FIXT.1.1 SOH parser, order codecs &amp; session state machine.</strong>
</p>

<p align="center">
  <a href="https://github.com/anomalyco/blood"><img src="https://img.shields.io/badge/Blood-0.0.28-dc2626?style=flat-square" alt="Blood 0.0.28" /></a>
  <img src="https://img.shields.io/badge/caps-none%20%5B%5D-dc2626?style=flat-square" alt="caps: []" />
  <a href="https://github.com/jackrdye/blood-mutants"><img src="https://img.shields.io/badge/mutants-98.68%25-238636?style=flat-square" alt="Mutation kill rate 98.68%" /></a>
  <a href="LICENSE-MIT"><img src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-1f6feb?style=flat-square" alt="MIT OR Apache-2.0" /></a>
</p>

<p align="center">
  <a href="#worked-demo-strict-fix-44-newordersingle-roundtrip--sequence-gap-detection">Demo</a> ·
  <a href="#install">Quickstart</a> ·
  <a href="#verification--performance-scorecard">Scorecard</a> ·
  <a href="https://github.com/blood-finance">Blood Finance Org</a>
</p>

> [!WARNING]
> **Pre-alpha / unaudited.** Built on pre-alpha `anomalyco/blood` (`v0.0.28`). Not audited and not intended for production real-money funds — use synthetic data only.

## Worked Demo: Strict FIX 4.4 `NewOrderSingle` Roundtrip + Sequence Gap Detection

Encode and decode a typed FIX 4.4 limit order (`35=D`) with exact integer fixed-point `Decimal` price (`185.4250`) and quantity (`100.00`), rejecting bad `9=BodyLength`, `10=CheckSum`, or duplicate tags fail-closed, and classify inbound session sequences deterministically:

```blood
namespace demo

pub fn roundtrip_and_check_seq() -> blood_fix.InSeqAction fails { blood_fix.Error } {
    let order: blood_fix.NewOrderSingle = blood_fix.NewOrderSingle {
        header: blood_fix.FixHeader {
            version: blood_fix.FixVersion.Fix44,
            sender_comp_id: "CLIENT1",
            target_comp_id: "BROKER1",
            msg_seq_num: 42,
            sending_time: "20261229-20:45:00.123",
            poss_dup: false,
        },
        cl_ord_id: "ORD-20261229-0001",
        handl_inst: .None,
        symbol: "AAPL",
        side: blood_fix.Side.Buy,
        transact_time: "20261229-20:45:00.123",
        order_qty: blood_fix.Decimal { mantissa: 10000i64, scale: 2u8 },       // 100.00
        ord_type: blood_fix.OrdType.Limit,
        price: .Some(blood_fix.Decimal { mantissa: 1854250i64, scale: 4u8 }),  // 185.4250
        time_in_force: .Some(blood_fix.TimeInForce.Day),
    }

    let wire: Vec<u8> = blood_fix.encode_new_order_single(order)?
    let decoded: blood_fix.NewOrderSingle = blood_fix.decode_new_order_single(wire)?
    assert decoded == order

    // Pure session engine expects seq 40, receives seq 42 -> requests resend [40..41]
    let sess: blood_fix.SessionState = blood_fix.SessionState.with_seqs(40, 1)?
    sess.on_inbound_seq(decoded.header.msg_seq_num, decoded.header.poss_dup)
}
```

## Install

```sh
blood pkg add github:blood-finance/blood-fix@v0.1.0 --name blood_fix
```

Or pin directly in `package.blood` with zero ambient capabilities:

```blood
deps: [
    Dep {
        name: "blood_fix"
        source: .Git {
            url: "https://github.com/blood-finance/blood-fix"
            tag: "v0.1.0"
        }
        caps: []
    }
]
```

```sh
blood pkg lock && blood map blood_fix
```

> Star `blood-fix` to keep a fail-closed FIX 4.2/4.4/FIXT.1.1 wire codec and deterministic sequence engine handy.

## Verification & Performance Scorecard

| Axis | Verified Status (`Blood 0.0.28 #43475fb3` check/lint/test/fuzz; baseline mutants/benches `0.0.26`, Apple M4 Max) |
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

See [bench/compare/README.md](bench/compare/README.md) for the reproducible Rust `-O3` (owned `String` fields vs. zero-copy `&[u8]` caveat) and Python stdlib comparison harness.

## Contributing & Security

See [AGENTS.md](AGENTS.md) (for coding agents & fast repo orientation), [CONTRIBUTING.md](CONTRIBUTING.md), and [SECURITY.md](SECURITY.md).

## License

Dual-licensed under **`MIT OR Apache-2.0`** ([LICENSE-MIT](LICENSE-MIT) / [LICENSE-APACHE](LICENSE-APACHE)).

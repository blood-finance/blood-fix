# `blood-fix` — Cross-Language Comparison Harness

Reproducible apples-to-apples benchmarks comparing pre-alpha **Blood `0.0.26` (`-O3`)** against **Rust `1.100.1` (`-C opt-level=3`)** and **Python `3.9.6` (stdlib)** decoding the exact same 172-byte FIX 4.4 `NewOrderSingle` (`35=D`) wire message.

## How to Reproduce

```sh
./bench/compare/run.sh
```

## Measured Results (Apple M4 Max)

| Workload | Blood `0.0.26` (`-O3`) | Rust `1.100.1` (`-O3`) | Python `3.9.6` (stdlib) | Honest Takeaway |
| :--- | ---: | ---: | ---: | :--- |
| **Decode FIX 4.4 `NewOrderSingle` (`35=D`)** *(172B SOH frame: `8=`/`9=`/`35=`/`10=` envelope + mod-256 checksum + duplicate-tag bitset + printable ASCII checks + fixed-point `Decimal` qty/price + owned struct)* | **271.4 ns** (~3.68M/s) | **336.2 ns** (~2.97M/s) | 11,346.6 ns (~88k/s) | Pre-alpha Blood is **1.24x faster than idiomatic owned-`String` Rust** and **41.8x faster than Python**, driven by Blood's 23-byte inline `str` representation avoiding per-field heap allocations for typical FIX IDs/symbols/timestamps. |

## Fairness & Caveats

- All three implementations decode the **byte-for-byte identical** 172-byte FIX 4.4 `NewOrderSingle` wire payload (`8=FIX.4.4`, `9=149`, 13 body fields, `10=137`) and perform strict envelope order checks, `BodyLength` and mod-256 `CheckSum` verification, duplicate-tag rejection (stack `[u64; 16]` bitset in Blood and Rust, `set` in Python), printable ASCII value validation, and integer fixed-point `Decimal` parsing (zero floats).
- **Important ownership caveat:** Both `blood_fix.NewOrderSingle` and the Rust baseline construct an **owned** struct (`str` in Blood, `String` in Rust). Blood `0.0.26`'s `str` stores up to 23 bytes inline (SSO), so all 6 string fields in this `NewOrderSingle` (`4..21` bytes) stay stack/inline without `malloc`, whereas Rust's standard `String` heap-allocates each field. A zero-copy borrowed Rust parser (`&'a str`) or an SSO crate (`compact_str`) would eliminate those 6 allocations and run faster than the owned `String` baseline.
- `blood_fix.decode_new_order_single` additionally builds an intermediate generic `FixMessage` (`Vec<FixField>`) before `NewOrderSingle.from_fix_message`, whereas the Rust baseline decodes directly into `NewOrderSingle`.

#!/usr/bin/env python3
"""Idiomatic Python stdlib baseline matching blood_fix.bench_decode_new_order_single."""

import statistics
import time

SOH = 0x01
WIRE = (
    b"8=FIX.4.4\x019=149\x0135=D\x0149=CLIENT1\x0156=BROKER1\x0134=42\x01"
    b"52=20261229-20:45:00.123\x0111=ORD-20261229-0001\x0155=AAPL\x0154=1\x01"
    b"60=20261229-20:45:00.123\x0138=100.00\x0140=2\x0144=185.4250\x0159=0\x01"
    b"10=137\x01"
)


def parse_decimal(text: str):
    if not text:
        raise ValueError("empty")
    neg = text[0] == "-"
    s = text[1:] if neg else text
    if "." in s:
        whole, frac = s.split(".", 1)
        assert whole.isdigit() and frac.isdigit() and len(frac) <= 18
        mag = int(whole + frac)
        scale = len(frac)
    else:
        assert s.isdigit()
        mag = int(s)
        scale = 0
    return (-mag if neg and mag != 0 else mag, scale)


def decode_new_order_single(wire: bytes) -> dict:
    assert len(wire) <= 65_536
    soh1 = wire.index(SOH)
    assert wire[:soh1] in (b"8=FIX.4.2", b"8=FIX.4.4", b"8=FIXT.1.1")
    soh2 = wire.index(SOH, soh1 + 1)
    assert wire[soh1 + 1 : soh1 + 3] == b"9="
    body_len = int(wire[soh1 + 3 : soh2])
    body_start = soh2 + 1
    cs_start = body_start + body_len
    assert cs_start + 7 == len(wire)
    assert wire[cs_start - 1] == SOH and wire[cs_start : cs_start + 3] == b"10=" and wire[-1] == SOH
    declared = int(wire[cs_start + 3 : cs_start + 6])
    assert declared == (sum(wire[:cs_start]) & 0xFF)

    raw_fields = wire[body_start : cs_start - 1].split(b"\x01")
    assert raw_fields[0] == b"35=D"
    seen = {8, 9, 10, 35}
    out = {"poss_dup": False}
    for f in raw_fields[1:]:
        tag_b, val_b = f.split(b"=", 1)
        assert tag_b and tag_b[0] != ord("0") and tag_b.isdigit()
        tag = int(tag_b)
        assert tag not in seen
        seen.add(tag)
        assert val_b and all(0x20 <= b <= 0x7E for b in val_b)
        val = val_b.decode("ascii")
        if tag == 49:
            out["sender_comp_id"] = val
        elif tag == 56:
            out["target_comp_id"] = val
        elif tag == 34:
            out["msg_seq_num"] = int(val)
        elif tag == 52:
            out["sending_time"] = val
        elif tag == 43:
            out["poss_dup"] = val == "Y"
        elif tag == 11:
            out["cl_ord_id"] = val
        elif tag == 55:
            out["symbol"] = val
        elif tag == 54:
            out["side"] = val
        elif tag == 60:
            out["transact_time"] = val
        elif tag == 38:
            out["order_qty"] = parse_decimal(val)
        elif tag == 40:
            out["ord_type"] = val
        elif tag == 44:
            out["price"] = parse_decimal(val)
        elif tag == 59:
            out["time_in_force"] = val
    assert out["ord_type"] != "2" or "price" in out
    return out


if __name__ == "__main__":
    d = decode_new_order_single(WIRE)
    assert d["msg_seq_num"] == 42 and d["price"] == (1854250, 4)
    for _ in range(1000):
        decode_new_order_single(WIRE)
    vals = []
    iters = 10_000
    for _ in range(15):
        t0 = time.perf_counter_ns()
        for _ in range(iters):
            decode_new_order_single(WIRE)
        vals.append((time.perf_counter_ns() - t0) / iters)
    print(f"python_decode_new_order_single: median={statistics.median(vals):.1f} ns/iter")

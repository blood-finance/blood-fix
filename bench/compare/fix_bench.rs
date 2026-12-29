use std::hint::black_box;
use std::time::Instant;

const SOH: u8 = 0x01;
const MAX_FIX_BYTES: usize = 65_536;
const MAX_FIX_FIELDS: usize = 256;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Decimal {
    mantissa: i64,
    scale: u8,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Buy,
    Sell,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum OrdType {
    Market,
    Limit,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TimeInForce {
    Day,
    GoodTillCancel,
    ImmediateOrCancel,
    FillOrKill,
}

#[allow(dead_code)]
struct NewOrderSingle {
    sender_comp_id: String,
    target_comp_id: String,
    msg_seq_num: u64,
    sending_time: String,
    poss_dup: bool,
    cl_ord_id: String,
    symbol: String,
    side: Side,
    transact_time: String,
    order_qty: Decimal,
    ord_type: OrdType,
    price: Option<Decimal>,
    time_in_force: Option<TimeInForce>,
}

fn parse_u64_ascii(b: &[u8]) -> Result<u64, &'static str> {
    if b.is_empty() {
        return Err("empty u64");
    }
    let mut acc = 0u64;
    for &ch in b {
        if !ch.is_ascii_digit() {
            return Err("bad digit");
        }
        acc = acc
            .checked_mul(10)
            .and_then(|v| v.checked_add((ch - b'0') as u64))
            .ok_or("overflow")?;
    }
    Ok(acc)
}

fn parse_tag(b: &[u8]) -> Result<u32, &'static str> {
    if b.is_empty() || b[0] == b'0' {
        return Err("bad tag");
    }
    let v = parse_u64_ascii(b)?;
    u32::try_from(v).map_err(|_| "tag overflow")
}

fn parse_decimal(b: &[u8]) -> Result<Decimal, &'static str> {
    if b.is_empty() {
        return Err("empty dec");
    }
    let mut idx = 0;
    let mut neg = false;
    if b[0] == b'-' {
        neg = true;
        idx = 1;
        if idx >= b.len() {
            return Err("sign only");
        }
    }
    let mut mag = 0u64;
    let mut scale = 0u8;
    let mut seen_dot = false;
    let mut seen_int = false;
    let mut seen_frac = false;
    while idx < b.len() {
        let ch = b[idx];
        if ch == b'.' {
            if seen_dot || !seen_int {
                return Err("bad dot");
            }
            seen_dot = true;
        } else if ch.is_ascii_digit() {
            if seen_dot {
                if scale >= 18 {
                    return Err("scale overflow");
                }
                scale += 1;
                seen_frac = true;
            } else {
                seen_int = true;
            }
            mag = mag
                .checked_mul(10)
                .and_then(|v| v.checked_add((ch - b'0') as u64))
                .ok_or("dec overflow")?;
        } else {
            return Err("bad dec char");
        }
        idx += 1;
    }
    if !seen_int || (seen_dot && !seen_frac) {
        return Err("incomplete dec");
    }
    let mantissa = if mag == 0 {
        0
    } else if neg {
        if mag > (i64::MAX as u64) + 1 {
            return Err("i64 underflow");
        }
        if mag == (i64::MAX as u64) + 1 {
            i64::MIN
        } else {
            -(mag as i64)
        }
    } else {
        if mag > i64::MAX as u64 {
            return Err("i64 overflow");
        }
        mag as i64
    };
    Ok(Decimal { mantissa, scale })
}

fn scan_field(wire: &[u8], start: usize, limit: usize) -> Result<(u32, &[u8], usize), &'static str> {
    if start >= limit {
        return Err("truncated");
    }
    let mut eq = None;
    let mut soh = None;
    for (off, &ch) in wire[start..limit].iter().enumerate() {
        if ch == SOH {
            soh = Some(start + off);
            break;
        }
        if ch == b'=' && eq.is_none() {
            eq = Some(start + off);
        }
    }
    let soh = soh.ok_or("no soh")?;
    let eq = eq.ok_or("no eq")?;
    let tag = parse_tag(&wire[start..eq])?;
    let val = &wire[eq + 1..soh];
    if val.is_empty() || val.iter().any(|&c| c < 0x20 || c > 0x7E) {
        return Err("bad value");
    }
    Ok((tag, val, soh + 1))
}

fn decode_new_order_single(wire: &[u8]) -> Result<NewOrderSingle, &'static str> {
    if wire.len() > MAX_FIX_BYTES {
        return Err("max bytes");
    }
    let (tag1, v1, next1) = scan_field(wire, 0, wire.len())?;
    if tag1 != 8 || (v1 != b"FIX.4.2" && v1 != b"FIX.4.4" && v1 != b"FIXT.1.1") {
        return Err("bad begin string");
    }
    let (tag2, v2, body_start) = scan_field(wire, next1, wire.len())?;
    if tag2 != 9 {
        return Err("missing body length");
    }
    let body_len = parse_u64_ascii(v2)? as usize;
    if body_len == 0 || wire.len() < body_start + 7 || body_len != wire.len() - body_start - 7 {
        return Err("body length mismatch");
    }
    let cs_start = body_start + body_len;
    if wire[cs_start - 1] != SOH
        || &wire[cs_start..cs_start + 3] != b"10="
        || wire[cs_start + 6] != SOH
    {
        return Err("bad trailer");
    }
    let d0 = wire[cs_start + 3];
    let d1 = wire[cs_start + 4];
    let d2 = wire[cs_start + 5];
    if !d0.is_ascii_digit() || !d1.is_ascii_digit() || !d2.is_ascii_digit() {
        return Err("bad checksum digits");
    }
    let declared = (d0 - b'0') as usize * 100 + (d1 - b'0') as usize * 10 + (d2 - b'0') as usize;
    let expected: usize = wire[..cs_start].iter().map(|&b| b as usize).sum::<usize>() & 0xFF;
    if declared != expected {
        return Err("checksum mismatch");
    }

    let (tag3, v3, mut pos) = scan_field(wire, body_start, cs_start)?;
    if tag3 != 35 || v3 != b"D" {
        return Err("bad msg type");
    }

    let mut seen = [0u64; 16];
    seen[0] = (1u64 << 8) | (1u64 << 9) | (1u64 << 10) | (1u64 << 35);
    let mut extra_tags: Vec<u32> = Vec::new();
    let mut total_fields = 4usize;

    let mut sender = None;
    let mut target = None;
    let mut seq = None;
    let mut sending_time = None;
    let mut poss_dup = false;
    let mut cl_ord_id = None;
    let mut symbol = None;
    let mut side = None;
    let mut transact_time = None;
    let mut order_qty = None;
    let mut ord_type = None;
    let mut price = None;
    let mut time_in_force = None;

    while pos < cs_start {
        if total_fields >= MAX_FIX_FIELDS {
            return Err("max fields");
        }
        let (tag, val, next_pos) = scan_field(wire, pos, cs_start)?;
        if tag < 1024 {
            let word = (tag / 64) as usize;
            let bit = 1u64 << (tag % 64);
            if (seen[word] & bit) != 0 {
                return Err("duplicate tag");
            }
            seen[word] |= bit;
        } else {
            if extra_tags.contains(&tag) {
                return Err("duplicate tag");
            }
            extra_tags.push(tag);
        }
        let s = std::str::from_utf8(val).map_err(|_| "utf8")?;
        match tag {
            49 => sender = Some(s.to_owned()),
            56 => target = Some(s.to_owned()),
            34 => {
                let n = parse_u64_ascii(val)?;
                if n == 0 { return Err("zero seq"); }
                seq = Some(n);
            }
            52 => sending_time = Some(s.to_owned()),
            43 => poss_dup = match val { b"Y" => true, b"N" => false, _ => return Err("bad poss_dup") },
            11 => cl_ord_id = Some(s.to_owned()),
            55 => symbol = Some(s.to_owned()),
            54 => side = Some(match val { b"1" => Side::Buy, b"2" => Side::Sell, _ => return Err("bad side") }),
            60 => transact_time = Some(s.to_owned()),
            38 => {
                let q = parse_decimal(val)?;
                if q.mantissa <= 0 { return Err("bad qty"); }
                order_qty = Some(q);
            }
            40 => ord_type = Some(match val { b"1" => OrdType::Market, b"2" => OrdType::Limit, _ => return Err("bad ord_type") }),
            44 => price = Some(parse_decimal(val)?),
            59 => time_in_force = Some(match val {
                b"0" => TimeInForce::Day,
                b"1" => TimeInForce::GoodTillCancel,
                b"3" => TimeInForce::ImmediateOrCancel,
                b"4" => TimeInForce::FillOrKill,
                _ => return Err("bad tif"),
            }),
            _ => {}
        }
        total_fields += 1;
        pos = next_pos;
    }

    let resolved_ord_type = ord_type.ok_or("missing ord_type")?;
    if matches!(resolved_ord_type, OrdType::Limit) && price.is_none() {
        return Err("missing price");
    }
    Ok(NewOrderSingle {
        sender_comp_id: sender.ok_or("missing 49")?,
        target_comp_id: target.ok_or("missing 56")?,
        msg_seq_num: seq.ok_or("missing 34")?,
        sending_time: sending_time.ok_or("missing 52")?,
        poss_dup,
        cl_ord_id: cl_ord_id.ok_or("missing 11")?,
        symbol: symbol.ok_or("missing 55")?,
        side: side.ok_or("missing 54")?,
        transact_time: transact_time.ok_or("missing 60")?,
        order_qty: order_qty.ok_or("missing 38")?,
        ord_type: resolved_ord_type,
        price,
        time_in_force,
    })
}

fn main() {
    // Byte-for-byte identical FIX 4.4 NewOrderSingle (172B) produced by blood_fix.bench_sample_new_order_single
    let wire = b"8=FIX.4.4\x019=149\x0135=D\x0149=CLIENT1\x0156=BROKER1\x0134=42\x0152=20261229-20:45:00.123\x0111=ORD-20261229-0001\x0155=AAPL\x0154=1\x0160=20261229-20:45:00.123\x0138=100.00\x0140=2\x0144=185.4250\x0159=0\x0110=137\x01";
    let check = decode_new_order_single(wire).unwrap();
    assert_eq!(check.msg_seq_num, 42);
    assert_eq!(check.price.unwrap().mantissa, 1854250);

    for _ in 0..10_000 {
        black_box(decode_new_order_single(black_box(wire)).unwrap());
    }
    let samples = 15;
    let iters = 200_000;
    let mut vals = Vec::with_capacity(samples);
    let mut acc = 0u64;
    for _ in 0..samples {
        let t0 = Instant::now();
        for _ in 0..iters {
            let d = decode_new_order_single(black_box(wire)).unwrap();
            acc = acc.wrapping_add(d.msg_seq_num);
            if let Some(px) = d.price {
                acc = acc.wrapping_add(px.mantissa as u64);
            }
        }
        vals.push(t0.elapsed().as_nanos() as f64 / iters as f64);
    }
    black_box(acc);
    vals.sort_by(|a, b| a.partial_cmp(b).unwrap());
    println!("rust_decode_new_order_single: median={:.1} ns/iter", vals[samples / 2]);
}

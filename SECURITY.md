# Security Policy (`blood-fix`)

> **Pre-Alpha / Unaudited:** Built on pre-alpha `anomalyco/blood` (`v0.0.28`). Do not deploy in production trading or order-routing systems without an independent security and protocol audit.

## Security Scope

High-priority issues for `blood-fix` include:
- Wire framing desynchronization (`8=BeginString`, `9=BodyLength`, `35=MsgType`, `10=CheckSum` smuggling, trailing-byte bypasses, or duplicate-tag acceptance)
- Control-byte (`SOH` / CR / LF / NUL) injection or non-ASCII value acceptance inside FIX tag values
- Decoder traps, panics, OOB reads, integer overflows/underflows in `Decimal`, `BodyLength`, or `MsgSeqNum`
- Session sequence state-machine bugs (`PossDupFlag` bypasses, sequence rollback, or off-by-one resend ranges)

## Private Disclosure

Do **not** file public issues for security bugs. Report privately via **GitHub Security Advisories** ("Security" → "Report a vulnerability") with a minimal reproducer.

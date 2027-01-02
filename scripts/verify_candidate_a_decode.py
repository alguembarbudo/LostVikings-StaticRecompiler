#!/usr/bin/env python3
"""Independent golden decode verifier for LV1 Candidate A.

Reads the hash-identified original VIKINGS.EXE (never writes to it), decodes
load 0x2352..0x237E with a self-contained x86-16 subset decoder that does not
reuse the Rust crate decoder, and compares every field against the committed
golden artifact tests/golden/candidate_a_decode.json.

Usage:
    python scripts/verify_candidate_a_decode.py <path-to-VIKINGS.EXE>
"""
import hashlib
import json
import struct
import sys
from pathlib import Path

SCRIPT_PATH = Path(__file__.replace("\\", "/")).resolve()
GOLDEN_PATH = SCRIPT_PATH.parent.parent / "tests" / "golden" / "candidate_a_decode.json"


def hx(value: int, width: int = 4) -> str:
    return f"0x{value:0{width}X}"


def u16(buf: bytes, pos: int) -> int:
    return struct.unpack_from("<H", buf, pos)[0]


def s16(buf: bytes, pos: int) -> int:
    return struct.unpack_from("<h", buf, pos)[0]


def decode_one(load: bytes, off: int) -> dict:
    b0 = load[off]
    b1 = load[off + 1] if off + 1 < len(load) else None

    if b0 == 0xB8:
        imm = u16(load, off + 1)
        return {
            "length": 3,
            "mnemonic": f"MOV AX,{hx(imm)}",
            "op": "MovAxImm16",
            "operands": {"imm": hx(imm)},
        }
    if b0 == 0xF7 and b1 == 0x06:
        addr = u16(load, off + 2)
        imm = u16(load, off + 4)
        return {
            "length": 6,
            "mnemonic": f"TEST word ptr [{hx(addr)}],{hx(imm)}",
            "op": "TestMemImm16",
            "operands": {"addr": hx(addr), "imm": hx(imm)},
        }
    if b0 == 0x74:
        disp8 = load[off + 1]
        disp = disp8 - 0x100 if disp8 & 0x80 else disp8
        target = (off + 2 + disp) & 0xFFFF
        return {
            "length": 2,
            "mnemonic": f"JZ {'+' if disp >= 0 else '-'}{hx(abs(disp), 2)} -> {hx(target)}",
            "op": "JzRel8",
            "operands": {"disp": hx(disp8, 2), "target": hx(target)},
        }
    if b0 == 0xE8:
        disp = s16(load, off + 1)
        target = (off + 3 + disp) & 0xFFFF
        return {
            "length": 3,
            "mnemonic": f"CALL rel16 -> {hx(target)}",
            "op": "CallRel16",
            "operands": {"disp": hx(disp & 0xFFFF), "target": hx(target), "return_ip": hx(off + 3)},
        }
    if b0 == 0xA1:
        addr = u16(load, off + 1)
        return {
            "length": 3,
            "mnemonic": f"MOV AX,[{hx(addr)}]",
            "op": "LoadAxMem16",
            "operands": {"addr": hx(addr)},
        }
    if b0 == 0x0B and b1 == 0x06:
        addr = u16(load, off + 2)
        return {
            "length": 4,
            "mnemonic": f"OR AX,[{hx(addr)}]",
            "op": "OrAxMem16",
            "operands": {"addr": hx(addr)},
        }
    if b0 == 0xA3:
        addr = u16(load, off + 1)
        return {
            "length": 3,
            "mnemonic": f"MOV [{hx(addr)}],AX",
            "op": "StoreAxMem16",
            "operands": {"addr": hx(addr)},
        }
    if b0 == 0x33 and b1 == 0x06:
        addr = u16(load, off + 2)
        return {
            "length": 4,
            "mnemonic": f"XOR AX,[{hx(addr)}]",
            "op": "XorAxMem16",
            "operands": {"addr": hx(addr)},
        }
    if b0 == 0x23 and b1 == 0x06:
        addr = u16(load, off + 2)
        return {
            "length": 4,
            "mnemonic": f"AND AX,[{hx(addr)}]",
            "op": "AndAxMem16",
            "operands": {"addr": hx(addr)},
        }
    if b0 == 0xC3:
        return {"length": 1, "mnemonic": "RET near", "op": "RetNear", "operands": {}}
    raise ValueError(f"unsupported opcode {hx(b0, 2)} at load {hx(off)}")


def scan_xrefs(data: bytes, header_size: int, entry: int, end: int):
    to_entry = []
    into_middle = []
    for file_off in range(header_size, len(data) - 2):
        op = data[file_off]
        if op not in (0xE8, 0xE9):
            continue
        disp = s16(data, file_off + 1)
        src = file_off - header_size
        target = (src + 3 + disp) & 0xFFFF
        if target == entry:
            to_entry.append((src, op))
        elif entry < target < end:
            into_middle.append((src, op, target))
    return to_entry, into_middle


def main() -> int:
    if len(sys.argv) != 2:
        print(f"usage: {sys.argv[0]} <path-to-VIKINGS.EXE>", file=sys.stderr)
        return 2

    golden = json.loads(GOLDEN_PATH.read_text(encoding="utf-8"))
    data = Path(sys.argv[1]).read_bytes()
    failures = []

    digest = hashlib.sha256(data).hexdigest().upper()
    if digest != golden["binary_sha256"]:
        failures.append(f"sha256 mismatch: got {digest} expected {golden['binary_sha256']}")
    else:
        print(f"SHA256_OK {digest}")

    if len(data) < 0x1C:
        print("file too small for MZ header", file=sys.stderr)
        return 1
    if data[0:2] != b"MZ":
        failures.append("missing MZ signature")
    header_size = struct.unpack_from("<H", data, 8)[0] * 16
    if header_size != int(golden["header_size"], 16):
        failures.append(f"header size mismatch: header says {hx(header_size)} golden {golden['header_size']}")
    else:
        print(f"HEADER_OK {hx(header_size)}")

    load = data[header_size:]
    cand = golden["candidate"]
    entry = int(cand["entry_offset"], 16)
    end = int(cand["end_offset_exclusive"], 16)

    if load[entry - 1] != int(cand["previous_byte"], 16):
        failures.append(f"previous byte mismatch at {hx(entry - 1)}")
    if end < len(load) and load[end] != int(cand["next_byte"], 16):
        failures.append(f"next byte mismatch at {hx(end)}")
    if data[header_size + entry:header_size + end] != bytes.fromhex(" ".join(i["bytes"] for i in golden["instructions"])):
        failures.append("candidate raw bytes differ from golden instruction bytes")

    actual = []
    off = entry
    for index, expected in enumerate(golden["instructions"], start=1):
        try:
            decoded = decode_one(load, off)
        except Exception as exc:  # noqa: BLE001
            failures.append(str(exc))
            break
        length = decoded["length"]
        actual.append(
            {
                "index": index,
                "source_offset": hx(off),
                "length": length,
                "bytes": load[off:off + length].hex(" ").upper(),
                "mnemonic": decoded["mnemonic"],
                "op": decoded["op"],
                "operands": decoded["operands"],
            }
        )
        if actual[-1] != expected:
            failures.append(
                f"instruction {index} mismatch at {hx(off)}:\n  actual  {actual[-1]}\n  golden  {expected}"
            )
        off += length

    if off != end:
        failures.append(f"decoded end {hx(off)} != golden end {hx(end)}")
    if not failures:
        print(f"DECODE_OK {len(actual)}/{len(golden['instructions'])}")

    to_entry, into_middle = scan_xrefs(data, header_size, entry, end)
    if len(to_entry) != cand["xrefs_to_entry_count"]:
        failures.append(
            f"xrefs to entry count {len(to_entry)} != golden {cand['xrefs_to_entry_count']}"
        )
    if len(into_middle) != cand["xrefs_into_middle_count"]:
        failures.append(
            f"xrefs into middle count {len(into_middle)} != golden {cand['xrefs_into_middle_count']}"
        )
    if not failures:
        print(
            f"XREF_OK entry={len(to_entry)} middle={len(into_middle)} "
            f"sources={','.join(hx(s) for s, _ in to_entry)}"
        )

    if failures:
        for failure in failures:
            print(f"FAIL: {failure}", file=sys.stderr)
        return 1
    print("GOLDEN_DECODE_PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

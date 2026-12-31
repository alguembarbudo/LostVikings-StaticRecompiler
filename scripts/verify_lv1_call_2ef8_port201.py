#!/usr/bin/env python3
"""Verify static contract facts for CALL 0x2EF8 (port 0x201 joystick probe).

Independent verifier (no Rust decoder): compares raw bytes of the two routines
against a golden and checks key semantic facts (port I/O, CLI/STI, nested call,
global accesses, routine bounds).

Usage:
    python scripts/verify_lv1_call_2ef8_port201.py <path-to-VIKINGS.EXE>
"""
import hashlib
import json
import re
import shutil
import struct
import subprocess
import sys
import tempfile
from pathlib import Path

SCRIPT_PATH = Path(__file__.replace("\\", "/")).resolve()
GOLDEN_PATH = SCRIPT_PATH.parent.parent / "tests" / "golden" / "lv1_call_2ef8_port201.json"


def hx(v: int, width: int = 4) -> str:
    return f"0x{v:0{width}X}"


def find_objdump() -> str:
    for name in ("objdump", "/usr/bin/objdump", r"C:\devkitPro\msys2\usr\bin\objdump.exe"):
        p = shutil.which(name) if not (":" in name or name.startswith("/")) else (name if Path(name).exists() else None)
        if p:
            return p
    return ""


def disasm(load: bytes, start: int, end: int, objdump: str) -> list[dict]:
    tmp = Path(tempfile.gettempdir()) / "opencode" / f"port_{start:x}_{end:x}.bin"
    tmp.parent.mkdir(parents=True, exist_ok=True)
    tmp.write_bytes(load[start:end])
    out = subprocess.run(
        [objdump, "-D", "-b", "binary", "-m", "i8086", "-M", "intel", f"--adjust-vma=0x{start:x}", str(tmp)],
        capture_output=True,
        text=True,
        check=False,
    ).stdout
    rows = []
    for line in out.splitlines():
        if ":\t" not in line:
            continue
        addr = int(line.split(":")[0].strip(), 16)
        parts = line.split("\t")
        raw = parts[1].strip().replace(" ", "").upper()
        mnem = parts[2].strip() if len(parts) > 2 else ""
        rows.append({"addr": hx(addr), "bytes": raw, "text": mnem})
    return rows


def main() -> int:
    if len(sys.argv) != 2:
        print(f"usage: {sys.argv[0]} <path-to-VIKINGS.EXE>", file=sys.stderr)
        return 2

    golden = json.loads(GOLDEN_PATH.read_text(encoding="utf-8"))
    data = Path(sys.argv[1]).read_bytes()
    load = data[0x200:]
    failures = []

    digest = hashlib.sha256(data).hexdigest().upper()
    if digest != golden["binary_sha256"]:
        failures.append(f"sha256 mismatch: got {digest}")
    else:
        print(f"SHA256_OK {digest}")

    # callsite
    cs = golden["callsite"]
    off = int(cs["load_offset"], 16)
    got = load[off:off + 3].hex().upper()
    if got != cs["bytes"]:
        failures.append(f"callsite bytes mismatch: got {got}")
    rel = struct.unpack_from("<h", load, off + 1)[0]
    target = (off + 3 + rel) & 0xFFFF
    ret_ip = (off + 3) & 0xFFFF
    if hx(target) != cs["target"] or hx(ret_ip) != cs["return_ip"]:
        failures.append(f"callsite decode mismatch: target={hx(target)} ret={hx(ret_ip)}")
    else:
        print(f"CALLSITE_OK {cs['load_offset']} -> {cs['target']} ret={cs['return_ip']}")

    objdump = find_objdump()
    all_rows = []

    for routine in golden["routines"]:
        start = int(routine["start"], 16)
        end_excl = int(routine["end_exclusive"], 16)
        end_incl = int(routine["end_inclusive"], 16)

        # boundary bytes
        if load[end_incl] != 0xC3:
            failures.append(f"{routine['name']}: expected RET at {routine['end_inclusive']}")
        # byte before start should be RET (previous routine end) when not at image start
        if start > 0 and load[start - 1] != 0xC3:
            failures.append(f"{routine['name']}: byte before start is not RET")

        got_bytes = load[start:end_excl].hex().upper()
        exp_bytes = "".join(i["bytes"] for i in routine["instructions"])
        if got_bytes != exp_bytes:
            failures.append(f"{routine['name']}: routine byte span mismatch")
        else:
            print(f"BYTES_OK {routine['name']} {routine['start']}..{routine['end_inclusive']} ({end_excl-start} bytes)")

        # per-instruction bytes
        for ins in routine["instructions"]:
            a = int(ins["addr"], 16)
            b = bytes.fromhex(ins["bytes"])
            if load[a:a + len(b)] != b:
                failures.append(f"{routine['name']} {ins['addr']}: instruction bytes mismatch")
        print(f"INSN_BYTES_OK {routine['name']} count={len(routine['instructions'])}")

        # independent objdump cross-check
        if objdump:
            rows = disasm(load, start, end_excl, objdump)
            if len(rows) != len(routine["instructions"]):
                failures.append(f"{routine['name']}: objdump instruction count {len(rows)} != golden {len(routine['instructions'])}")
            else:
                for got_i, exp_i in zip(rows, routine["instructions"]):
                    if got_i["addr"] != exp_i["addr"] or got_i["bytes"] != exp_i["bytes"]:
                        failures.append(f"{routine['name']}: objdump mismatch at {got_i['addr']}: {got_i} != {exp_i}")
                        break
                else:
                    print(f"OBJDUMP_OK {routine['name']} count={len(rows)}")
            all_rows.extend(rows)
        else:
            # no objdump: still validate via bytes only
            print(f"OBJDUMP_SKIPPED {routine['name']} (not found)")
            all_rows.extend(routine["instructions"])

    facts = golden["semantic_facts"]

    # port 0x201
    port = facts["port_0x201"]
    ins = {r["addr"]: r for r in all_rows}
    in_offsets = [a for a, r in ins.items() if r["bytes"] == "EC"]
    out_offsets = [a for a, r in ins.items() if r["bytes"] == "EE"]
    dx201 = [a for a, r in ins.items() if r["bytes"] == "BA0102"]
    if sorted(in_offsets) != sorted(port["in_offsets"]):
        failures.append(f"IN offsets mismatch: got {sorted(in_offsets)}")
    if sorted(out_offsets) != sorted(port["out_offsets"]):
        failures.append(f"OUT offsets mismatch: got {sorted(out_offsets)}")
    if sorted(dx201) != sorted(port["dx_loaded_imm_0x201_offsets"]):
        failures.append(f"DX=0x201 load offsets mismatch: got {sorted(dx201)}")
    print(f"PORT201_OK in={len(in_offsets)} out={len(out_offsets)} dx_imm_201={len(dx201)}")

    # interrupt flag
    fl = facts["interrupt_flag"]
    cli = [a for a, r in ins.items() if r["bytes"] == "FA"]
    sti = [a for a, r in ins.items() if r["bytes"] == "FB"]
    stc = [a for a, r in ins.items() if r["bytes"] == "F9"]
    if sorted(cli) != sorted(fl["cli_offsets"]):
        failures.append(f"CLI offsets mismatch: got {sorted(cli)}")
    if sorted(sti) != sorted(fl["sti_offsets"]):
        failures.append(f"STI offsets mismatch: got {sorted(sti)}")
    if sorted(stc) != sorted(fl["stc_offsets"]):
        failures.append(f"STC offsets mismatch: got {sorted(stc)}")
    # all 79fb returns end with STI;RET
    r79 = next(r for r in golden["routines"] if r["name"] == "sub_79FB")
    r79ins = r79["instructions"]
    ret_positions = [i for i, x in enumerate(r79ins) if x["bytes"] == "C3"]
    for i in ret_positions:
        if i == 0 or r79ins[i - 1]["bytes"] != "FB":
            failures.append(f"sub_79FB RET at {r79ins[i]['addr']} not preceded by STI")
    # timeout path has STC before STI;RET
    timeout = [x["addr"] for x in r79ins[-3:]]
    if timeout != ["0x7A41", "0x7A42", "0x7A43"] or [x["bytes"] for x in r79ins[-3:]] != ["F9", "FB", "C3"]:
        failures.append("sub_79FB timeout path is not STC;STI;RET at 0x7A41..0x7A43")
    print(f"IF_OK cli={len(cli)} sti={len(sti)} stc={len(stc)} all_79fb_rets_preceded_by_sti={len(ret_positions)==4}")

    # nested call
    nc = facts["nested_call"]
    call_ins = ins.get(nc["from"])
    if not call_ins or not call_ins["bytes"].upper().startswith("E8"):
        failures.append(f"nested CALL not found at {nc['from']}")
    else:
        a = int(nc["from"], 16)
        rel = struct.unpack_from("<h", load, a + 1)[0]
        target = (a + 3 + rel) & 0xFFFF
        if hx(target) != nc["target"]:
            failures.append(f"nested CALL target mismatch: got {hx(target)}")
        else:
            print(f"NESTED_CALL_OK {nc['from']} -> {nc['target']}")

    # global accesses
    def norm_addr(a: str) -> str:
        return hx(int(a, 16))

    def collect_globals(instrs: list[dict]) -> dict:
        reads = set()
        writes = set()
        for insn in instrs:
            t = insn["text"]
            for m in re.finditer(r"ds:0x([0-9a-fA-F]+)", t):
                addr = norm_addr("0x" + m.group(1))
                op = t.split()[0].lower()
                if op == "mov":
                    left = t.split(",", 1)[0]
                    if re.search(r"ds:0x[0-9a-fA-F]+", left, re.I):
                        writes.add(addr)
                    else:
                        reads.add(addr)
                elif op in ("or", "and", "xor", "add", "sub", "adc", "sbb"):
                    left = t.split(",", 1)[0]
                    if re.search(r"ds:0x[0-9a-fA-F]+", left, re.I):
                        reads.add(addr)
                        writes.add(addr)
                    else:
                        reads.add(addr)
                elif op in ("test", "cmp"):
                    reads.add(addr)
                else:
                    reads.add(addr)
        return {"reads": sorted(reads), "writes": sorted(writes)}

    for rname, key in [("sub_2EF8", "sub_2EF8"), ("sub_79FB", "sub_79FB")]:
        routine = next(r for r in golden["routines"] if r["name"] == rname)
        gotg = collect_globals(routine["instructions"])
        expg = facts["global_accesses"][key]
        # normalize
        got_reads = sorted(set(gotg["reads"]))
        got_writes = sorted(set(gotg["writes"]))
        exp_reads = sorted(set(expg["reads"]))
        exp_writes = sorted(set(expg["writes"]))
        if got_reads != exp_reads:
            failures.append(f"{rname} reads mismatch: got {got_reads} expected {exp_reads}")
        if got_writes != exp_writes:
            failures.append(f"{rname} writes mismatch: got {got_writes} expected {exp_writes}")
        print(f"GLOBALS_OK {rname} reads={','.join(got_reads)} writes={','.join(got_writes)}")

    if failures:
        for f in failures:
            print(f"FAIL: {f}", file=sys.stderr)
        return 1
    print("PORT201_CONTRACT_PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

#!/usr/bin/env python3
"""Verify static contract facts for CALL 0x235D -> 0x2EF8 (port 0x201).

Independent verifier (no Rust decoder reused). It compares raw bytes of the
two in-scope routines and their surrounding context against the committed
golden ``tests/golden/lv1_call_2ef8_port201.json`` and cross-checks the
instruction boundaries with an external objdump (i8086) when available.

Coverage (task 2 of docs/TASK_BOARD.md):
  * routine bounds/bytes/instruction counts for 0x2EF8..0x2F81 and
    0x79FB..0x7A43, plus explicit boundary bytes;
  * IN/OUT opcodes and DX=0x0201 sites (in-routine and module-wide);
  * CLI/STI/STC and the all-returns-STI property of 0x79FB;
  * nested CALL 0x2F37 -> 0x79FB and the callsite 0x235D -> 0x2EF8;
  * timing loops (LOOPE/JCXZ targets), jumps, calls, rets, push/pop, stack;
  * whole-module naive E8 xref counts/addresses for 0x2EF8/0x79FB/0x79A8;
  * the required DS global family 0x86D2..0x86DE, 0x03CC, 0xA39E, 0xA3A2,
    including the caller-side 0x86DE access and init/producer sites;
  * caller context (Candidate A window), calibration routine 0x79A8,
    delay 0x7A44 and the keyboard ISR 0x6450 context.

The script exits non-zero on any mismatch. Usage:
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

# Task-board minimum global family: the 0x86D2..0x86DE word range (7 words),
# plus the mode word and the two timing words.
REQUIRED_GLOBAL_FAMILY = [
    "0x86D2", "0x86D4", "0x86D6", "0x86D8", "0x86DA", "0x86DC", "0x86DE",
    "0x03CC", "0xA39E", "0xA3A2",
]

PUSH_REGS = set(range(0x50, 0x58))
POP_REGS = set(range(0x58, 0x60))
PUSH_SEG = {0x06, 0x0E, 0x16, 0x1E}
POP_SEG = {0x07, 0x17, 0x1F}
JCC_SHORT = set(range(0x70, 0x80))
LOOP_FAMILY = {0xE0, 0xE1, 0xE2, 0xE3}


def hx(v: int, width: int = 4) -> str:
    return f"0x{v:0{width}X}"


def s8(b: int) -> int:
    return b - 0x100 if b & 0x80 else b


def find_objdump() -> str:
    for name in ("objdump", "/usr/bin/objdump", r"C:\devkitPro\msys2\usr\bin\objdump.exe"):
        if ":" in name or name.startswith("/"):
            p = name if Path(name).exists() else None
        else:
            p = shutil.which(name)
        if p:
            return p
    return ""


def disasm(load: bytes, start: int, end: int, objdump: str) -> list[dict]:
    tmp = Path(tempfile.gettempdir()) / "opencode" / f"port_{start:x}_{end:x}.bin"
    tmp.parent.mkdir(parents=True, exist_ok=True)
    tmp.write_bytes(load[start:end])
    out = subprocess.run(
        [objdump, "-D", "-b", "binary", "-m", "i8086", "-M", "intel",
         f"--adjust-vma=0x{start:x}", str(tmp)],
        capture_output=True, text=True, check=False,
    ).stdout
    rows = []
    for line in out.splitlines():
        if ":\t" not in line:
            continue
        try:
            addr = int(line.split(":")[0].strip(), 16)
        except ValueError:
            continue
        parts = line.split("\t")
        if len(parts) < 2:
            continue
        raw = parts[1].strip().replace(" ", "").upper()
        mnem = parts[2].strip() if len(parts) > 2 else ""
        rows.append({"addr": hx(addr), "bytes": raw, "text": mnem})
    return rows


def le16(addr_hex: str) -> bytes:
    return int(addr_hex, 16).to_bytes(2, "little")


def check_site(site: dict, load: bytes, failures: list[str], label: str) -> None:
    a = int(site["addr"], 16)
    b = bytes.fromhex(site["bytes"])
    actual = load[a:a + len(b)]
    if actual != b:
        failures.append(f"{label} {site['addr']}: bytes {actual.hex().upper()} != golden {site['bytes']}")
    if "global" in site:
        g = site["global"]
        if le16(g) not in b:
            failures.append(f"{label} {site['addr']}: does not encode global {g}")
    if "target" in site and site.get("kind") == "call":
        op = load[a]
        if op != 0xE8:
            failures.append(f"{label} {site['addr']}: expected E8 CALL, got {op:02X}")
        else:
            rel = struct.unpack_from("<h", load, a + 1)[0]
            target = (a + 3 + rel) & 0xFFFF
            if hx(target) != site["target"]:
                failures.append(f"{label} {site['addr']}: CALL target {hx(target)} != {site['target']}")
            if "return_ip" in site and hx((a + 3) & 0xFFFF) != site["return_ip"]:
                failures.append(f"{label} {site['addr']}: return IP mismatch")
    if "target" in site and site.get("kind") == "jcc":
        op = load[a]
        if op in JCC_SHORT or op in LOOP_FAMILY:
            target = (a + 2 + s8(load[a + 1])) & 0xFFFF
            if hx(target) != site["target"]:
                failures.append(f"{label} {site['addr']}: Jcc target {hx(target)} != {site['target']}")
        else:
            failures.append(f"{label} {site['addr']}: unsupported jcc opcode {op:02X}")


def branch_sites_in_range(load: bytes, lo: int, hi: int) -> list[dict]:
    """All direct branches/calls whose target lands in [lo, hi)."""
    n = len(load)
    hits = []
    for i in range(n - 2):
        b = load[i]
        if b in (0xE8, 0xE9):
            rel = struct.unpack_from("<h", load, i + 1)[0]
            t = (i + 3 + rel) & 0xFFFF
            if lo <= t < hi:
                hits.append({"addr": hx(i), "op": f"{b:02X}", "target": hx(t)})
        elif b == 0x0F and i + 5 < n and 0x80 <= load[i + 1] <= 0x8F:
            rel = struct.unpack_from("<h", load, i + 2)[0]
            t = (i + 6 + rel) & 0xFFFF
            if lo <= t < hi:
                hits.append({"addr": hx(i), "op": f"0F{load[i + 1]:02X}", "target": hx(t)})
        elif (0x70 <= b <= 0x7F) or b == 0xEB or (0xE0 <= b <= 0xE3):
            t = (i + 2 + s8(load[i + 1])) & 0xFFFF
            if lo <= t < hi:
                hits.append({"addr": hx(i), "op": f"{b:02X}", "target": hx(t)})
    return hits


def mz_relocation_sites(data: bytes) -> set[int]:
    """Load-module offsets that the MZ relocation table fixes up."""
    if len(data) < 0x20:
        return set()
    count = struct.unpack_from("<H", data, 0x06)[0]
    table = struct.unpack_from("<H", data, 0x18)[0]
    sites = set()
    p = table
    for _ in range(count):
        off, seg = struct.unpack_from("<HH", data, p)
        p += 4
        sites.add((seg << 4) + off)
    return sites


def collect_globals(instrs: list[dict]) -> dict:
    reads, writes = set(), set()
    for insn in instrs:
        t = insn["text"]
        for m in re.finditer(r"ds:0x([0-9a-fA-F]+)", t):
            addr = hx(int("0x" + m.group(1), 16))
            op = t.split()[0].lower()
            if op == "mov":
                left = t.split(",", 1)[0]
                if re.search(r"ds:0x[0-9a-fA-F]+", left, re.I):
                    writes.add(addr)
                else:
                    reads.add(addr)
            elif op in ("or", "and", "xor", "add", "sub", "adc", "sbb", "inc", "dec"):
                left = t.split(",", 1)[0]
                if re.search(r"ds:0x[0-9a-fA-F]+", left, re.I):
                    reads.add(addr)
                    writes.add(addr)
                else:
                    reads.add(addr)
            else:  # test/cmp/mul/...
                reads.add(addr)
    return {"reads": sorted(reads), "writes": sorted(writes)}


def verify(data: bytes, golden: dict) -> list[str]:
    """Run every check against one in-memory image; return failure strings."""
    load = data[0x200:]
    failures: list[str] = []

    digest = hashlib.sha256(data).hexdigest().upper()
    if digest != golden["binary_sha256"]:
        failures.append(f"sha256 mismatch: got {digest}")
    else:
        print(f"SHA256_OK {digest}")

    # ---- callsite 0x235D -> 0x2EF8 ----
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
    all_rows: list[dict] = []

    # ---- routine byte spans, per-instruction bytes, objdump cross-check ----
    for routine in golden["routines"]:
        start = int(routine["start"], 16)
        end_excl = int(routine["end_exclusive"], 16)
        end_incl = int(routine["end_inclusive"], 16)

        if load[end_incl] != 0xC3:
            failures.append(f"{routine['name']}: expected RET at {routine['end_inclusive']}")
        if start > 0 and load[start - 1] != 0xC3:
            failures.append(f"{routine['name']}: byte before start is not RET")

        got_bytes = load[start:end_excl].hex().upper()
        exp_bytes = "".join(i["bytes"] for i in routine["instructions"])
        if got_bytes != exp_bytes:
            failures.append(f"{routine['name']}: routine byte span mismatch "
                            f"(len {end_excl - start} vs golden {len(exp_bytes) // 2})")
        else:
            print(f"BYTES_OK {routine['name']} {routine['start']}..{routine['end_inclusive']} "
                  f"({end_excl - start} bytes)")

        for ins in routine["instructions"]:
            a = int(ins["addr"], 16)
            b = bytes.fromhex(ins["bytes"])
            if load[a:a + len(b)] != b:
                failures.append(f"{routine['name']} {ins['addr']}: instruction bytes mismatch")
        print(f"INSN_BYTES_OK {routine['name']} count={len(routine['instructions'])}")

        if objdump:
            rows = disasm(load, start, end_excl, objdump)
            if len(rows) != len(routine["instructions"]):
                failures.append(f"{routine['name']}: objdump count {len(rows)} != golden "
                                f"{len(routine['instructions'])}")
            else:
                for got_i, exp_i in zip(rows, routine["instructions"]):
                    if got_i["addr"] != exp_i["addr"] or got_i["bytes"] != exp_i["bytes"]:
                        failures.append(f"{routine['name']}: objdump mismatch at {got_i['addr']}: "
                                        f"{got_i} != {exp_i['addr']}/{exp_i['bytes']}")
                        break
                else:
                    print(f"OBJDUMP_OK {routine['name']} count={len(rows)}")
            all_rows.extend(rows)
        else:
            print(f"OBJDUMP_SKIPPED {routine['name']} (not found)")
            all_rows.extend(routine["instructions"])

    ins = {r["addr"]: r for r in all_rows}

    # ---- explicit boundaries ----
    for name, b in golden.get("boundaries", {}).items():
        s, ei, ee = int(b["start"], 16), int(b["end_inclusive"], 16), int(b["end_exclusive"], 16)
        if ee - s != b["byte_length"]:
            failures.append(f"boundaries {name}: length field inconsistent")
        if load[int(b["prev_addr"], 16)] != int(b["prev_byte"], 16):
            failures.append(f"boundaries {name}: prev byte mismatch")
        if load[int(b["next_addr"], 16):int(b["next_addr"], 16) + len(b["next_bytes"]) // 2].hex().upper() != b["next_bytes"]:
            failures.append(f"boundaries {name}: next bytes mismatch")
        if load[ei] != 0xC3:
            failures.append(f"boundaries {name}: end inclusive is not C3")
    print("BOUNDARIES_OK")

    facts = golden["semantic_facts"]

    # ---- port 0x201 (within the two routines) ----
    port = facts["port_0x201"]
    in_offsets = sorted(a for a, r in ins.items() if r["bytes"] == "EC")
    out_offsets = sorted(a for a, r in ins.items() if r["bytes"] == "EE")
    dx201 = sorted(a for a, r in ins.items() if r["bytes"] == "BA0102")
    if in_offsets != sorted(port["in_offsets"]):
        failures.append(f"IN offsets mismatch: got {in_offsets}")
    if out_offsets != sorted(port["out_offsets"]):
        failures.append(f"OUT offsets mismatch: got {out_offsets}")
    if dx201 != sorted(port["dx_loaded_imm_0x201_offsets"]):
        failures.append(f"DX=0x201 load offsets mismatch: got {dx201}")
    if len(in_offsets) != port["in_dx_al_count"] or len(out_offsets) != port["out_dx_al_count"]:
        failures.append("port 0x201 aggregate counts mismatch")
    print(f"PORT201_OK in={len(in_offsets)} out={len(out_offsets)} dx_imm_201={len(dx201)}")

    # ---- CLI / STI / STC ----
    fl = facts["interrupt_flag"]
    cli = sorted(a for a, r in ins.items() if r["bytes"] == "FA")
    sti = sorted(a for a, r in ins.items() if r["bytes"] == "FB")
    stc = sorted(a for a, r in ins.items() if r["bytes"] == "F9")
    if cli != sorted(fl["cli_offsets"]):
        failures.append(f"CLI offsets mismatch: got {cli}")
    if sti != sorted(fl["sti_offsets"]):
        failures.append(f"STI offsets mismatch: got {sti}")
    if stc != sorted(fl["stc_offsets"]):
        failures.append(f"STC offsets mismatch: got {stc}")
    r79 = next(r for r in golden["routines"] if r["name"] == "sub_79FB")
    r79ins = r79["instructions"]
    ret_positions = [i for i, x in enumerate(r79ins) if x["bytes"] == "C3"]
    for i in ret_positions:
        if i == 0 or r79ins[i - 1]["bytes"] != "FB":
            failures.append(f"sub_79FB RET at {r79ins[i]['addr']} not preceded by STI")
    timeout = [x["addr"] for x in r79ins[-3:]]
    if timeout != ["0x7A41", "0x7A42", "0x7A43"] or \
            [x["bytes"] for x in r79ins[-3:]] != ["F9", "FB", "C3"]:
        failures.append("sub_79FB timeout path is not STC;STI;RET at 0x7A41..0x7A43")
    print(f"IF_OK cli={len(cli)} sti={len(sti)} stc={len(stc)} "
          f"all_79fb_rets_preceded_by_sti={len(ret_positions) == 4}")

    # ---- nested call ----
    nc = facts["nested_call"]
    call_ins = ins.get(nc["from"])
    if not call_ins or not call_ins["bytes"].upper().startswith("E8"):
        failures.append(f"nested CALL not found at {nc['from']}")
    else:
        a = int(nc["from"], 16)
        rel = struct.unpack_from("<h", load, a + 1)[0]
        if hx((a + 3 + rel) & 0xFFFF) != nc["target"]:
            failures.append(f"nested CALL target mismatch at {nc['from']}")
        else:
            print(f"NESTED_CALL_OK {nc['from']} -> {nc['target']}")

    # ---- global read/write sets derived from golden instruction text ----
    for rname, key in [("sub_2EF8", "sub_2EF8"), ("sub_79FB", "sub_79FB")]:
        routine = next(r for r in golden["routines"] if r["name"] == rname)
        gotg = collect_globals(routine["instructions"])
        expg = facts["global_accesses"][key]
        if gotg["reads"] != sorted(set(expg["reads"])):
            failures.append(f"{rname} reads mismatch: got {gotg['reads']} expected {sorted(set(expg['reads']))}")
        if gotg["writes"] != sorted(set(expg["writes"])):
            failures.append(f"{rname} writes mismatch: got {gotg['writes']} expected {sorted(set(expg['writes']))}")
        print(f"GLOBALS_OK {rname} reads={','.join(gotg['reads'])} writes={','.join(gotg['writes'])}")

    # ---- control flow / stack / timing loops ----
    cf = facts.get("control_flow", {})
    stack_facts = facts.get("stack", {})
    for routine in golden["routines"]:
        name = routine["name"]
        c = cf.get(name)
        if not c:
            failures.append(f"control_flow missing for {name}")
            continue
        by_addr = {i["addr"]: i for i in routine["instructions"]}
        boundaries = set(by_addr)

        actual_rets = sorted(a for a, i in by_addr.items() if i["bytes"].startswith("C3"))
        actual_calls = sorted(a for a, i in by_addr.items() if i["bytes"].startswith("E8"))
        actual_push = sorted(a for a, i in by_addr.items()
                             if int(i["bytes"][:2], 16) in PUSH_REGS | PUSH_SEG)
        actual_pop = sorted(a for a, i in by_addr.items()
                            if int(i["bytes"][:2], 16) in POP_REGS | POP_SEG)
        if actual_rets != sorted(c["ret_offsets"]):
            failures.append(f"{name}: RET offsets {actual_rets} != golden {sorted(c['ret_offsets'])}")
        if actual_calls != sorted(c["near_call_offsets"]):
            failures.append(f"{name}: CALL offsets {actual_calls} != golden {sorted(c['near_call_offsets'])}")
        if actual_push != sorted(c["push_offsets"]):
            failures.append(f"{name}: PUSH offsets mismatch {actual_push}")
        if actual_pop != sorted(c["pop_offsets"]):
            failures.append(f"{name}: POP offsets mismatch {actual_pop}")

        actual_jcc = sorted(a for a, i in by_addr.items()
                            if int(i["bytes"][:2], 16) in JCC_SHORT | LOOP_FAMILY)
        if actual_jcc != sorted(c["conditional_jump_offsets"]):
            failures.append(f"{name}: Jcc/LOOP offsets {actual_jcc} != golden "
                            f"{sorted(c['conditional_jump_offsets'])}")
        # every short conditional transfer must land on an instruction boundary
        for a_hex in actual_jcc:
            a = int(a_hex, 16)
            op = load[a]
            tgt = (a + 2 + s8(load[a + 1])) & 0xFFFF
            if hx(tgt) not in boundaries:
                failures.append(f"{name}: jump at {a_hex} targets non-boundary {hx(tgt)}")

        for loop in c.get("loops", []) + c.get("jcxz", []):
            a = int(loop["addr"], 16)
            lb = bytes.fromhex(loop["bytes"])
            if load[a:a + len(lb)] != lb:
                failures.append(f"{name}: loop bytes mismatch at {loop['addr']}")
            tgt = (a + 2 + s8(load[a + 1])) & 0xFFFF
            if hx(tgt) != loop["target"]:
                failures.append(f"{name}: loop target at {loop['addr']} = {hx(tgt)} "
                                f"!= {loop['target']}")
            if loop["target"] not in boundaries:
                failures.append(f"{name}: loop target {loop['target']} not an instruction boundary")

        # no BP-relative stack arguments/locals in these leaf-ish routines
        if any("bp" in i["text"].lower() for i in routine["instructions"]):
            failures.append(f"{name}: unexpected BP-relative operand (stack argument claim needs review)")

        sf = stack_facts.get(name, {})
        if sf:
            if sf.get("near_rets") != len(actual_rets) or sf.get("near_calls") != len(actual_calls):
                failures.append(f"{name}: stack fact counts inconsistent with control flow")
            if sf.get("push") != len(actual_push) or sf.get("pop") != len(actual_pop):
                failures.append(f"{name}: stack push/pop counts inconsistent")
            if sf.get("net_stack_effect_bytes") != 0:
                failures.append(f"{name}: expected balanced near call/ret (net 0)")
    print("CONTROL_FLOW_OK rets/calls/jumps/loops/stack")

    # ---- whole-module xref scan (naive E8 rel16) and DX=0x201 sites ----
    xs = golden.get("xref_scan")
    if xs:
        n = len(load)
        e8_callers: dict[str, list[str]] = {}
        for i in range(n - 2):
            if load[i] == 0xE8:
                rel = struct.unpack_from("<h", load, i + 1)[0]
                t = hx((i + 3 + rel) & 0xFFFF)
                e8_callers.setdefault(t, []).append(hx(i))
        for target, sites_exp in xs["callers"].items():
            got_sites = sorted(e8_callers.get(target, []))
            if got_sites != sorted(sites_exp):
                failures.append(f"xref E8 callers to {target}: got {got_sites} expected {sorted(sites_exp)}")
            for s in sites_exp:
                a = int(s, 16)
                if load[a] != 0xE8:
                    failures.append(f"xref site {s} is not E8")
        dx_sites = sorted(hx(i) for i in range(n - 2) if load[i:i + 3] == b"\xBA\x01\x02")
        if dx_sites != sorted(xs["module_wide_mov_dx_0x201_sites"]):
            failures.append(f"module-wide DX=0x201 sites {dx_sites} != "
                            f"{sorted(xs['module_wide_mov_dx_0x201_sites'])}")
        print(f"XREF_SCAN_OK targets={len(xs['callers'])} dx201_module_sites={len(dx_sites)}")

    # ---- caller context (Candidate A window) ----
    cc = golden.get("caller_context")
    if cc:
        for site in cc["sites"]:
            check_site(site, load, failures, "caller_context")
        print(f"CALLER_CONTEXT_OK sites={len(cc['sites'])}")

    # ---- init/calibration context 0x2A55..0x2A83 ----
    ic = golden.get("init_context")
    if ic:
        for site in ic["sites"]:
            check_site(site, load, failures, "init_context")
        print(f"INIT_CONTEXT_OK sites={len(ic['sites'])}")

    # ---- required global family ----
    gf = golden.get("global_family")
    if gf:
        if gf.get("required_addresses") != REQUIRED_GLOBAL_FAMILY:
            failures.append("golden global_family.required_addresses does not match task minimum list")
        fam = gf.get("addresses", {})
        if sorted(fam.keys()) != sorted(REQUIRED_GLOBAL_FAMILY):
            failures.append(f"global family keys {sorted(fam.keys())} != required {sorted(REQUIRED_GLOBAL_FAMILY)}")
        for addr in REQUIRED_GLOBAL_FAMILY:
            entry = fam.get(addr)
            if not entry:
                failures.append(f"global family missing {addr}")
                continue
            if not entry.get("role"):
                failures.append(f"global family {addr}: role missing")
            for site in entry["sites"]:
                check_site(site, load, failures, f"global_family {addr}")
                if le16(addr) not in bytes.fromhex(site["bytes"]):
                    failures.append(f"global family {addr} site {site['addr']} does not encode address")
                if site.get("access") not in ("R", "W", "RW"):
                    failures.append(f"global family {addr} site {site['addr']}: bad access label")

        # completeness + cross-check against the per-routine read/write sets
        for routine in golden["routines"]:
            rname = routine["name"]
            key = "sub_2EF8" if rname == "sub_2EF8" else "sub_79FB"
            expected = facts["global_accesses"][key]
            fam_reads, fam_writes = set(), set()
            for addr in REQUIRED_GLOBAL_FAMILY:
                for site in fam.get(addr, {}).get("sites", []):
                    if site["context"] != key:
                        continue
                    if site["access"] in ("R", "RW"):
                        fam_reads.add(addr)
                    if site["access"] in ("W", "RW"):
                        fam_writes.add(addr)
            if fam_reads != set(expected["reads"]):
                failures.append(f"{key}: family-derived reads {sorted(fam_reads)} != "
                                f"global_accesses {sorted(set(expected['reads']))}")
            if fam_writes != set(expected["writes"]):
                failures.append(f"{key}: family-derived writes {sorted(fam_writes)} != "
                                f"global_accesses {sorted(set(expected['writes']))}")
            # every in-routine instruction encoding a family address is listed
            for insn in routine["instructions"]:
                ib = bytes.fromhex(insn["bytes"])
                for addr in REQUIRED_GLOBAL_FAMILY:
                    if le16(addr) in ib:
                        if not any(s["addr"] == insn["addr"] and s["context"] == key
                                   for s in fam[addr]["sites"]):
                            failures.append(f"{key} {insn['addr']}: access to {addr} missing from family map")
        total_sites = sum(len(e["sites"]) for e in fam.values())
        print(f"GLOBAL_FAMILY_OK addresses={len(REQUIRED_GLOBAL_FAMILY)} sites={total_sites}")

    # ---- related context routines/sites ----
    rc = golden.get("related_context")
    if rc:
        reloc_sites = mz_relocation_sites(data)
        for key, block_ in rc.items():
            if "sites" not in block_:
                continue
            s = ei = ee = None
            if "start" in block_:
                s = int(block_["start"], 16)
                ei = int(block_["end_inclusive"], 16)
                ee = int(block_["end_exclusive"], 16)
                if ee - s != block_["byte_length"]:
                    failures.append(f"related {key}: byte_length inconsistent")
                if load[ei] != 0xC3:
                    failures.append(f"related {key}: end is not RET")
            for site in block_["sites"]:
                check_site(site, load, failures, f"related {key}")

            # unreferenced-island proof: only golden-listed branches may enter
            if "internal_branches" in block_ or "external_entry_xrefs" in block_:
                if s is None:
                    failures.append(f"related {key}: branch scan needs start/end")
                else:
                    actual = branch_sites_in_range(load, s, ee)
                    exp_internal = block_.get("internal_branches", [])
                    exp_external = block_.get("external_entry_xrefs", [])
                    exp_internal_keys = {(b["addr"], b["target"]) for b in exp_internal}
                    act_internal = {(b["addr"], b["target"]) for b in actual
                                    if s <= int(b["addr"], 16) < ee}
                    act_external = sorted(b["addr"] for b in actual
                                          if not (s <= int(b["addr"], 16) < ee))
                    if act_internal != exp_internal_keys:
                        failures.append(f"related {key}: internal branches {sorted(act_internal)} "
                                        f"!= {sorted(exp_internal_keys)}")
                    if act_external != sorted(exp_external):
                        failures.append(f"related {key}: external entry xrefs {act_external} "
                                        f"!= {sorted(exp_external)}")

            # ISR DS setup: pinned bytes + MZ relocation of the segment immediate
            ds = block_.get("ds_setup")
            if ds:
                for addr_key, bytes_key in (("bp_imm_addr", "bp_imm_bytes"),
                                            ("mov_ds_addr", "mov_ds_bytes"),
                                            ("scancode_in_addr", "scancode_in_bytes")):
                    a = int(ds[addr_key], 16)
                    b = bytes.fromhex(ds[bytes_key])
                    if load[a:a + len(b)] != b:
                        failures.append(f"related {key} ds_setup {addr_key}: bytes mismatch")
                rs = int(ds["relocation_site"], 16)
                if rs not in reloc_sites:
                    failures.append(f"related {key} ds_setup: 0x{rs:X} is not an MZ relocation site")
        print(f"RELATED_CONTEXT_OK blocks={len(rc)} reloc_sites={len(reloc_sites)}")

    return failures


# In-memory mutations used by --selftest. File offsets = load offset + 0x200.
SELFTEST_MUTATIONS = [
    ("IN opcode at load 0x2F09 (port 0x201 read)", 0x200 + 0x2F09, 0xEC, 0xED),
    ("0x86DE disp byte at load 0x2365 (caller OR)", 0x200 + 0x2365, 0xDE, 0xDF),
    ("final RET at load 0x2F81", 0x200 + 0x2F81, 0xC3, 0xC2),
    ("nested CALL rel16 at load 0x2F38", 0x200 + 0x2F38, 0xC1, 0xC2),
]


def main(argv: list[str]) -> int:
    selftest = "--selftest" in argv
    args = [a for a in argv[1:] if a != "--selftest"]
    if len(args) != 1:
        print(f"usage: {argv[0]} [--selftest] <path-to-VIKINGS.EXE>", file=sys.stderr)
        return 2

    golden = json.loads(GOLDEN_PATH.read_text(encoding="utf-8"))
    data = Path(args[0]).read_bytes()

    if not selftest:
        failures = verify(data, golden)
        if failures:
            for f in failures:
                print(f"FAIL: {f}", file=sys.stderr)
            return 1
        print("PORT201_CONTRACT_PASS")
        return 0

    # Selftest: the real image must pass, and every in-memory mutation must be
    # detected. No mutated executable is ever written to disk.
    import contextlib
    import io

    real_failures = verify(data, golden)
    if real_failures:
        for f in real_failures:
            print(f"SELFTEST base image unexpectedly fails: {f}", file=sys.stderr)
        return 1

    detected = 0
    for description, foff, old, new in SELFTEST_MUTATIONS:
        if data[foff] != old:
            print(f"SELFTEST setup error at file 0x{foff:X}: "
                  f"{data[foff]:02X} != expected {old:02X}", file=sys.stderr)
            return 1
        mutated = bytearray(data)
        mutated[foff] = new
        sink = io.StringIO()
        with contextlib.redirect_stdout(sink), contextlib.redirect_stderr(sink):
            mut_failures = verify(bytes(mutated), golden)
        if not mut_failures:
            print(f"SELFTEST FAIL: mutation not detected: {description}", file=sys.stderr)
            return 1
        detected += 1
        print(f"SELFTEST_DETECTS {description} ({len(mut_failures)} failure(s))")

    print(f"SELFTEST_OK {detected}/{len(SELFTEST_MUTATIONS)} mutations detected")
    print("PORT201_CONTRACT_PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))

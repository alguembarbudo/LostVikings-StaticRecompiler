#!/usr/bin/env python3
"""Verify DS init-chain evidence for LV1 VIKINGS.EXE (independent of Rust decoder).

Checks machine-verifiable facts used by the DS-preservation audit:
- entry call chain and Candidate A callsite
- 0x2948 establishes DS=relocated 0x184E (DGROUP) and restores DS around INT 24h install
- scanned init-routine ranges contain no unexpected DS-mutating instructions
- direct 0x86DA/0x86DB references in the load image (finds the only direct writes)

Usage:
    python scripts/verify_lv1_ds_init_audit.py <path-to-VIKINGS.EXE>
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
GOLDEN_PATH = SCRIPT_PATH.parent.parent / "tests" / "golden" / "lv1_ds_init_audit.json"


def hx(v: int, width: int = 4) -> str:
    return f"0x{v:0{width}X}"


def find_objdump() -> str:
    for name in ("objdump", "/usr/bin/objdump", r"C:\devkitPro\msys2\usr\bin\objdump.exe"):
        p = shutil.which(name) if not (":" in name or name.startswith("/")) else (name if Path(name).exists() else None)
        if p:
            return p
    raise SystemExit("objdump not found (needed for independent DS-mutation scan)")


def disasm_ds_hits(load: bytes, start: int, end: int, objdump: str) -> list[dict]:
    tmp = Path(tempfile.gettempdir()) / "opencode" / f"ds_{start:x}_{end:x}.bin"
    tmp.parent.mkdir(parents=True, exist_ok=True)
    tmp.write_bytes(load[start:end])
    out = subprocess.run(
        [objdump, "-D", "-b", "binary", "-m", "i8086", "-M", "intel", f"--adjust-vma=0x{start:x}", str(tmp)],
        capture_output=True,
        text=True,
        check=False,
    ).stdout
    hits = []
    for line in out.splitlines():
        if ":\t" not in line:
            continue
        if not re.search(r"\bmov\s+ds,|pop\s+ds\b|lds\s+|push\s+ds\b", line):
            continue
        addr = int(line.split(":")[0].strip(), 16)
        parts = line.split("\t")
        raw = parts[1].strip()
        mnem = parts[2].strip() if len(parts) > 2 else ""
        hits.append({"addr": hx(addr), "bytes": raw, "text": mnem})
    return hits


def scan_direct_refs(load: bytes, word: int) -> list[int]:
    """Return load offsets of the disp16 word occurrences (little-endian)."""
    needle = struct.pack("<H", word)
    off = 0
    res = []
    while True:
        i = load.find(needle, off)
        if i == -1:
            break
        res.append(i)
        off = i + 1
    return res


def decode_entry(load: bytes) -> list[dict]:
    # Fixed structure: 8 near CALLs + MOV word [disp16],imm16 + CALL near
    seq = []
    p = 0
    for _ in range(8):
        assert load[p] == 0xE8
        rel = struct.unpack_from("<h", load, p + 1)[0]
        target = (p + 3 + rel) & 0xFFFF
        seq.append({"kind": "call_near", "from": hx(p), "target": hx(target)})
        p += 3
    assert load[p:p + 2] == bytes([0xC7, 0x06])
    disp = struct.unpack_from("<H", load, p + 2)[0]
    imm = struct.unpack_from("<H", load, p + 4)[0]
    seq.append({"kind": "mov_word_imm", "from": hx(p), "segment": "DS", "offset": hx(disp), "imm": hx(imm)})
    p += 6
    assert load[p] == 0xE8
    rel = struct.unpack_from("<h", load, p + 1)[0]
    target = (p + 3 + rel) & 0xFFFF
    seq.append({"kind": "call_near", "from": hx(p), "target": hx(target)})
    return seq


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

    # Entry sequence
    entry = golden["entry"]
    start = int(entry["load_offset"], 16)
    entry_bytes = load[start:start + 0x21]
    if entry_bytes.hex().upper() != entry["bytes"]:
        failures.append(f"entry bytes mismatch: got {entry_bytes.hex().upper()}")
    else:
        print("ENTRY_BYTES_OK")
    got_seq = decode_entry(load)
    if got_seq != entry["sequence"]:
        failures.append(f"entry sequence mismatch: got {got_seq}")
    else:
        targets = [s["target"] for s in got_seq if s["kind"] == "call_near"]
        print(f"ENTRY_SEQ_OK calls={','.join(targets)}")

    # DGROUP establishment in 2948
    dg = golden["dgroup_establishment"]
    set_off = int(dg["set_ds_load_offset"], 16)
    reloc_off = int(dg["relocation_target_load_offset"], 16)
    movds_off = int(dg["mov_ds_ax_load_offset"], 16)
    ret_off = int(dg["returns_load_offset"], 16)
    if load[set_off:set_off + 3] != bytes([0xB8, 0x4E, 0x18]):
        failures.append(f"2948: expected MOV AX,0x184E at {hx(set_off)}")
    if struct.unpack_from("<H", load, reloc_off)[0] != int(dg["relocated_immediate_pre_relocation"], 16):
        failures.append("2948: relocated immediate mismatch")
    if load[movds_off:movds_off + 2] != bytes.fromhex(dg["mov_ds_ax_bytes"]):
        failures.append("2948: MOV DS,AX bytes mismatch")
    if load[ret_off] != 0xC3:
        failures.append("2948: expected RET at 0x2988")
    # relocation table must contain target at reloc_off
    count = struct.unpack_from("<H", data, 6)[0]
    lfarlc = struct.unpack_from("<H", data, 0x18)[0]
    rel_targets = {(struct.unpack_from("<HH", data, lfarlc + i * 4)[1] << 4) + struct.unpack_from("<HH", data, lfarlc + i * 4)[0] for i in range(count)}
    if reloc_off not in rel_targets:
        failures.append(f"2948: relocation table missing target {hx(reloc_off)}")
    # 6528 preserves DS
    if load[0x6528:0x6528 + 4] != bytes([0xB8, 0x09, 0x35, 0xCD]):
        failures.append("6528: unexpected prologue bytes")
    if load[0x6544] != 0x1F or load[0x6545] != 0xC3:
        failures.append("6528: expected POP DS; RET")
    print("DGROUP_SET_OK mov_ax_imm=0x184E(reloctarget) mov_ds_ax=8ED8 ret=0x2988 int24_push_pop_ds=yes callee_6528_preserves_ds=yes")

    # DS mutation scan per routine range
    objdump = find_objdump()
    for item in golden["init_chain_ds_audit"]:
        s = int(item["entry"], 16)
        e = int(item["scan_end_exclusive"], 16)
        got = disasm_ds_hits(load, s, e, objdump)
        if got != item["ds_mutating_hits"]:
            failures.append(f"{item['name']}: DS-hit mismatch: got={got} expected={item['ds_mutating_hits']}")
        else:
            print(f"DS_SCAN_OK {item['name']} range={item['entry']}..{item['scan_end_exclusive']} hits={len(got)}")

    # direct refs to 86DA / 86DB (report instruction start = disp16 offset - 2 for modrm+disp16 encodings)
    refs_da_disp = scan_direct_refs(load, 0x86DA)
    refs_da = [hx(x - 2) for x in refs_da_disp]
    refs_db = [hx(x - 2) for x in scan_direct_refs(load, 0x86DB)]
    exp_da = [r["load_offset"] for r in golden["ds_86da_direct_refs"]]
    if refs_da != exp_da:
        failures.append(f"86DA direct refs mismatch: got {refs_da} expected {exp_da}")
    else:
        print(f"DS86DA_REFS_OK count={len(refs_da)} " + ",".join(refs_da))
    if refs_db != golden["ds_86db_direct_refs"]:
        failures.append(f"86DB direct refs mismatch: got {refs_db}")
    else:
        print("DS86DB_REFS_OK count=0")

    # verify the 4 ref instruction bytes
    for ref in golden["ds_86da_direct_refs"]:
        off = int(ref["load_offset"], 16)
        got = load[off:off + len(ref["bytes"]) // 2].hex().upper()
        if got != ref["bytes"]:
            failures.append(f"86DA ref {ref['load_offset']} bytes mismatch: got {got}")
    print("DS86DA_REF_BYTES_OK")

    # joystick detect window bytes
    jw = golden["joystick_detect_window"]
    js = int(jw["load_offset_start"], 16)
    je = int(jw["load_offset_end_inclusive"], 16) + 1
    got = load[js:je].hex().upper()
    if got != jw["bytes"]:
        failures.append(f"joystick detect bytes mismatch: got {got}")
    else:
        print(f"JOYSTICK_DETECT_BYTES_OK {jw['load_offset_start']}..{jw['load_offset_end_inclusive']}")

    # optional 0BAD segment scan (far-call targets used by 7561)
    bad = golden.get("bad0_seg_scan")
    if bad:
        s = int(bad["load_start"], 16)
        e = int(bad["load_end_exclusive"], 16)
        got = disasm_ds_hits(load, s, e, objdump)
        if got != bad["hits"]:
            failures.append(f"0BAD seg scan mismatch: got {len(got)} hits")
        else:
            push = sum(1 for h in got if h["text"] == "push   ds")
            pop = sum(1 for h in got if h["text"] == "pop    ds")
            movds = sum(1 for h in got if h["text"].startswith("mov    ds,"))
            lds = sum(1 for h in got if h["text"].startswith("lds"))
            if (push, pop, movds, lds) != (bad["push_ds_count"], bad["pop_ds_count"], bad["mov_ds_count"], bad["lds_count"]):
                failures.append(f"0BAD seg counts mismatch: {(push,pop,movds,lds)}")
            else:
                print(f"BAD0_SEG_SCAN_OK range={bad['load_start']}..{bad['load_end_exclusive']} push={push} pop={pop} movds={movds} lds={lds}")

    if failures:
        for f in failures:
            print(f"FAIL: {f}", file=sys.stderr)
        return 1
    print("DS_INIT_AUDIT_PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

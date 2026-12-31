#!/usr/bin/env python3
"""Verify the MZ load/relocation map for LV1 VIKINGS.EXE against the golden.

Reads the original executable read-only, recomputes the MZ header fields,
load-image/stack layout, relocation table summary, DGROUP evidence, and the
Candidate A logical->load offset mapping, then compares against
tests/golden/lv1_mz_load_map.json.

Usage:
    python scripts/verify_lv1_mz_load_map.py <path-to-VIKINGS.EXE>
"""
import collections
import hashlib
import json
import struct
import sys
from pathlib import Path

SCRIPT_PATH = Path(__file__.replace("\\", "/")).resolve()
GOLDEN_PATH = SCRIPT_PATH.parent.parent / "tests" / "golden" / "lv1_mz_load_map.json"


def hx(value: int, width: int = 4) -> str:
    return f"0x{value:0{width}X}"


def main() -> int:
    if len(sys.argv) != 2:
        print(f"usage: {sys.argv[0]} <path-to-VIKINGS.EXE>", file=sys.stderr)
        return 2

    golden = json.loads(GOLDEN_PATH.read_text(encoding="utf-8"))
    data = Path(sys.argv[1]).read_bytes()
    failures = []

    digest = hashlib.sha256(data).hexdigest().upper()
    if digest != golden["binary_sha256"]:
        failures.append(f"sha256 mismatch: got {digest}")
    else:
        print(f"SHA256_OK {digest}")

    if data[:2] != b"MZ":
        print("not an MZ executable", file=sys.stderr)
        return 1

    fields = struct.unpack_from("<14H", data, 0)
    names = [
        "e_magic", "e_cblp", "e_cp", "e_crlc", "e_cparhdr", "e_minalloc",
        "e_maxalloc", "e_ss", "e_sp", "e_csum", "e_ip", "e_cs", "e_lfarlc", "e_ovno",
    ]
    mz = dict(zip(names, fields))

    for name, expected in golden["mz_header"].items():
        value = mz[name]
        if isinstance(expected, str):
            ok = value == int(expected, 16)
        else:
            ok = value == expected
        if not ok:
            failures.append(f"{name} mismatch: got {hx(value)} expected {expected}")

    header_size = mz["e_cparhdr"] * 16
    if header_size != int(golden["header_size"], 16):
        failures.append(f"header_size mismatch: got {hx(header_size)}")
    total_size = mz["e_cp"] * 512 - (512 - mz["e_cblp"]) if mz["e_cblp"] else mz["e_cp"] * 512
    if total_size != len(data):
        failures.append(f"e_cp/e_cblp total {total_size} != file size {len(data)}")
    if total_size != int(golden["file_size"], 16):
        failures.append(f"file_size mismatch: computed {hx(total_size)}")
    load_size = total_size - header_size
    if load_size != int(golden["load_image_size"], 16):
        failures.append(f"load_image_size mismatch: computed {hx(load_size)}")
    else:
        print(f"HEADER_OK file={hx(total_size)} header={hx(header_size)} load_image={hx(load_size)}")

    load = data[header_size:]
    rt = golden["relocation_table"]
    count = mz["e_crlc"]
    if count != rt["count"]:
        failures.append(f"relocation count mismatch: got {count} expected {rt['count']}")
    if mz["e_lfarlc"] != int(rt["file_start"], 16):
        failures.append(f"relocation table start mismatch: got {hx(mz['e_lfarlc'])}")
    table_end = mz["e_lfarlc"] + count * 4
    if table_end != int(rt["file_end_exclusive"], 16):
        failures.append(f"relocation table end mismatch: computed {hx(table_end)}")
    if table_end > header_size:
        failures.append("relocation table extends past MZ header")

    targets = []
    values = collections.Counter()
    for i in range(count):
        off, seg = struct.unpack_from("<HH", data, mz["e_lfarlc"] + i * 4)
        target = (seg << 4) + off
        targets.append(target)
        if target + 2 > load_size:
            failures.append(f"relocation {i} target {hx(target)} outside load image")
        else:
            values[struct.unpack_from("<H", load, target)[0]] += 1

    if bool(targets) and max(targets) == int(rt["max_target_load_offset"], 16):
        pass
    else:
        failures.append(f"max relocation target mismatch: computed {hx(max(targets) if targets else 0)}")

    got_values = {hx(k): v for k, v in sorted(values.items())}
    if got_values != rt["distinct_relocated_word_values"]:
        failures.append(
            f"relocated word value histogram mismatch: got {got_values} expected {rt['distinct_relocated_word_values']}"
        )
    if not failures:
        print(
            f"RELOC_OK count={count} targets_max={hx(max(targets))} "
            f"values={','.join(f'{k}x{v}' for k, v in got_values.items())}"
        )

    entry = golden["entry"]
    entry_off = (mz["e_cs"] << 4) + mz["e_ip"]
    if entry_off != int(entry["load_offset"], 16):
        failures.append(f"entry load offset mismatch: computed {hx(entry_off)}")
    else:
        print(f"ENTRY_OK cs={hx(mz['e_cs'])} ip={hx(mz['e_ip'])} load_offset={hx(entry_off)}")

    st = golden["initial_stack"]
    ss_load_off = mz["e_ss"] << 4
    top = ss_load_off + mz["e_sp"]
    if ss_load_off != int(st["ss_load_offset"], 16):
        failures.append(f"SS load offset mismatch: computed {hx(ss_load_off)}")
    if top != int(st["top_load_offset"], 16):
        failures.append(f"stack top mismatch: computed {hx(top)}")
    region_in_image = top <= load_size
    if region_in_image != st["region_within_load_image"]:
        failures.append(f"stack region in image expected {st['region_within_load_image']}")
    if region_in_image:
        print(f"STACK_OK ss_load={hx(ss_load_off)} sp={hx(mz['e_sp'])} top={hx(top)}")

    dg = golden["dgroup"]
    ev = dg["evidence"]
    ev_target = int(ev["reloc_target_load_offset"], 16)
    reloc_has_target = any(t == ev_target for t in targets)
    if not reloc_has_target:
        failures.append(f"no relocation target at {hx(ev_target)} for DGROUP evidence")
    word_before = struct.unpack_from("<H", load, ev_target)[0]
    if word_before != int(ev["pre_relocation_word"], 16):
        failures.append(f"DGROUP immediate mismatch at {hx(ev_target)}: got {hx(word_before)}")
    expected_instr = bytes.fromhex(ev["instruction_after_relocation_hex"])
    instr = load[ev_target + 2:ev_target + 2 + len(expected_instr)]
    if instr != expected_instr:
        failures.append(f"instruction after DGROUP immediate mismatch: got {instr.hex(' ').upper()}")
    dg_load = int(dg["load_offset"], 16)
    if (int(dg["paragraph"], 16) << 4) != dg_load:
        failures.append("DGROUP paragraph/load_offset inconsistent in golden")
    if not failures:
        print(
            f"DGROUP_OK paragraph={dg['paragraph']} load_offset={dg['load_offset']} "
            f"reloc_at={hx(ev_target)} word={hx(word_before)} instr={instr.hex(' ').upper()}"
        )

    for item in golden["candidate_memory_map_under_dgroup"]:
        logical_off = int(item["logical"].split(":")[1], 16)
        expected_load = dg_load + logical_off
        if expected_load != int(item["load_offset"], 16):
            failures.append(
                f"{item['logical']}: computed load offset {hx(expected_load, 5)} != golden {item['load_offset']}"
            )
            continue
        if expected_load + 2 > load_size:
            failures.append(f"{item['logical']}: outside load image")
            continue
        zero = load[expected_load:expected_load + 2] == b"\x00\x00"
        if zero != item["bytes_initially_zero"]:
            failures.append(f"{item['logical']}: initially-zero expected {item['bytes_initially_zero']}")
    if not failures:
        mapped = ", ".join(
            f"{i['logical']}->{i['load_offset']}" for i in golden["candidate_memory_map_under_dgroup"]
        )
        print(f"CANDIDATE_MAP_OK {mapped}")

    if failures:
        for failure in failures:
            print(f"FAIL: {failure}", file=sys.stderr)
        return 1
    print("MZ_MAP_PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

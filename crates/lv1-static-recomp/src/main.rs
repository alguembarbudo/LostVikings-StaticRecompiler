use lv1_static_recomp::{address, codegen_aarch64, codegen_c, decoder, discovery, ir, mz,
    CANDIDATE_A_BYTES, CANDIDATE_A_END, CANDIDATE_A_START,
    CANDIDATE_B_BYTES, CANDIDATE_B_END, CANDIDATE_B_START,
    CANDIDATE_C_BYTES, CANDIDATE_C_END, CANDIDATE_C_START,
    CANDIDATE_D_BYTES, CANDIDATE_D_END, CANDIDATE_D_START,
    CANDIDATE_E_BYTES, CANDIDATE_E_END, CANDIDATE_E_START,
    CANDIDATE_F_BYTES, CANDIDATE_F_END, CANDIDATE_F_START,
    CANDIDATE_G_BYTES, CANDIDATE_G_END, CANDIDATE_G_START,
    CANDIDATE_H_BYTES, CANDIDATE_H_END, CANDIDATE_H_START,
    CANDIDATE_I_BYTES, CANDIDATE_I_END, CANDIDATE_I_START,
    CANDIDATE_J_BYTES, CANDIDATE_J_END, CANDIDATE_J_START,
    CANDIDATE_K_BYTES, CANDIDATE_K_END, CANDIDATE_K_START,
};
use std::env;

fn usage() -> String {
    [
        "lv1-static-recomp (AOT x86-16 -> C/AArch64 subset)",
        "",
        "Usage:",
        "  lv1-static-recomp decode --candidate-a|--candidate-b",
        "  lv1-static-recomp decode --bytes-hex <HEX> --start <HEX|DEC> --end <HEX|DEC>",
        "  lv1-static-recomp emit-c --candidate-a|--candidate-b [--allow-call-stub]",
        "  lv1-static-recomp emit-aarch64 --candidate-a|--candidate-b [--allow-call-stub]",
        "  lv1-static-recomp emit-c --bytes-hex <HEX> --start <HEX|DEC> --end <HEX|DEC> [--allow-call-stub]",
        "",
        "Notes:",
        "  - Translates statically (AOT). No runtime x86 interpretation.",
        "  - Unsupported instructions/paths fail fast.",
        "  - Candidate A ZF=1 path is the intended first executable PoC; CALL target remains unresolved.",
    ].join("\n")
}

fn parse_u16(s: &str) -> Result<u16, String> {
    let t = s.trim();
    if let Some(h) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        u16::from_str_radix(h, 16).map_err(|e| format!("invalid hex u16 '{s}': {e}"))
    } else {
        t.parse::<u16>().map_err(|e| format!("invalid u16 '{s}': {e}"))
    }
}

fn parse_hex_bytes(s: &str) -> Result<Vec<u8>, String> {
    let cleaned: String = s.chars().filter(|c| !c.is_whitespace() && *c != ',' ).collect();
    if cleaned.len() % 2 == 0 && !s.contains(' ') && !s.contains(',') && !s.to_lowercase().contains("0x") {
        return (0..cleaned.len()).step_by(2).map(|i| u8::from_str_radix(&cleaned[i..i+2], 16).map_err(|e| e.to_string())).collect();
    }
    let mut out = Vec::new();
    for tok in s.replace(',', " ").split_whitespace() {
        let t = tok.trim().strip_prefix("0x").or_else(|| tok.trim().strip_prefix("0X")).unwrap_or(tok.trim());
        if t.is_empty() { continue; }
        out.push(u8::from_str_radix(t, 16).map_err(|e| format!("invalid hex byte '{tok}': {e}"))?);
    }
    if out.is_empty() { return Err("no bytes parsed".into()); }
    Ok(out)
}

fn get_flag(args: &[String], name: &str) -> bool { args.iter().any(|a| a == name) }
fn get_opt(args: &[String], name: &str) -> Option<String> {
    args.windows(2).find(|w| w[0] == name).map(|w| w[1].clone())
}

fn load_input(args: &[String]) -> Result<(Vec<u8>, u16, u16, String), String> {
    if get_flag(args, "--candidate-a") {
        let mut buf = vec![0u8; (CANDIDATE_A_END as usize) + 2];
        let start = CANDIDATE_A_START as usize;
        buf[start..start + CANDIDATE_A_BYTES.len()].copy_from_slice(CANDIDATE_A_BYTES);
        return Ok((buf, CANDIDATE_A_START, CANDIDATE_A_END, "candidate_a".into()));
    }
    if get_flag(args, "--candidate-b") {
        let mut buf = vec![0u8; (CANDIDATE_B_END as usize) + 2];
        let start = CANDIDATE_B_START as usize;
        buf[start..start + CANDIDATE_B_BYTES.len()].copy_from_slice(CANDIDATE_B_BYTES);
        return Ok((buf, CANDIDATE_B_START, CANDIDATE_B_END, "candidate_b".into()));
    }
    if get_flag(args, "--candidate-c") {
        let mut buf = vec![0u8; (CANDIDATE_C_END as usize) + 2];
        let start = CANDIDATE_C_START as usize;
        buf[start..start + CANDIDATE_C_BYTES.len()].copy_from_slice(CANDIDATE_C_BYTES);
        return Ok((buf, CANDIDATE_C_START, CANDIDATE_C_END, "candidate_c".into()));
    }
    if get_flag(args, "--candidate-d") {
        let mut buf = vec![0u8; (CANDIDATE_D_END as usize) + 2];
        let start = CANDIDATE_D_START as usize;
        buf[start..start + CANDIDATE_D_BYTES.len()].copy_from_slice(CANDIDATE_D_BYTES);
        return Ok((buf, CANDIDATE_D_START, CANDIDATE_D_END, "candidate_d".into()));
    }
    if get_flag(args, "--candidate-e") {
        let mut buf = vec![0u8; (CANDIDATE_E_END as usize) + 2];
        let start = CANDIDATE_E_START as usize;
        buf[start..start + CANDIDATE_E_BYTES.len()].copy_from_slice(CANDIDATE_E_BYTES);
        return Ok((buf, CANDIDATE_E_START, CANDIDATE_E_END, "candidate_e".into()));
    }
    if get_flag(args, "--candidate-f") {
        let mut buf = vec![0u8; (CANDIDATE_F_END as usize) + 2];
        let start = CANDIDATE_F_START as usize;
        buf[start..start + CANDIDATE_F_BYTES.len()].copy_from_slice(CANDIDATE_F_BYTES);
        return Ok((buf, CANDIDATE_F_START, CANDIDATE_F_END, "candidate_f".into()));
    }
    if get_flag(args, "--candidate-g") {
        let mut buf = vec![0u8; (CANDIDATE_G_END as usize) + 2];
        let start = CANDIDATE_G_START as usize;
        buf[start..start + CANDIDATE_G_BYTES.len()].copy_from_slice(CANDIDATE_G_BYTES);
        return Ok((buf, CANDIDATE_G_START, CANDIDATE_G_END, "candidate_g".into()));
    }
    if get_flag(args, "--candidate-h") {
        let mut buf = vec![0u8; (CANDIDATE_H_END as usize) + 2];
        let start = CANDIDATE_H_START as usize;
        buf[start..start + CANDIDATE_H_BYTES.len()].copy_from_slice(CANDIDATE_H_BYTES);
        return Ok((buf, CANDIDATE_H_START, CANDIDATE_H_END, "candidate_h".into()));
    }
    if get_flag(args, "--candidate-i") {
        let mut buf = vec![0u8; (CANDIDATE_I_END as usize) + 2];
        let start = CANDIDATE_I_START as usize;
        buf[start..start + CANDIDATE_I_BYTES.len()].copy_from_slice(CANDIDATE_I_BYTES);
        return Ok((buf, CANDIDATE_I_START, CANDIDATE_I_END, "candidate_i".into()));
    }
    if get_flag(args, "--candidate-j") {
        let mut buf = vec![0u8; (CANDIDATE_J_END as usize) + 2];
        let start = CANDIDATE_J_START as usize;
        buf[start..start + CANDIDATE_J_BYTES.len()].copy_from_slice(CANDIDATE_J_BYTES);
        return Ok((buf, CANDIDATE_J_START, CANDIDATE_J_END, "candidate_j".into()));
    }
    if get_flag(args, "--candidate-k") {
        let mut buf = vec![0u8; (CANDIDATE_K_END as usize) + 2];
        let start = CANDIDATE_K_START as usize;
        buf[start..start + CANDIDATE_K_BYTES.len()].copy_from_slice(CANDIDATE_K_BYTES);
        return Ok((buf, CANDIDATE_K_START, CANDIDATE_K_END, "candidate_k".into()));
    }
    let hex = get_opt(args, "--bytes-hex").ok_or("missing --bytes-hex or --candidate-a/--candidate-b")?;
    let start = parse_u16(&get_opt(args, "--start").ok_or("missing --start")?)?;
    let end = parse_u16(&get_opt(args, "--end").ok_or("missing --end")?)?;
    let bytes = parse_hex_bytes(&hex)?;
    let mut buf = vec![0u8; (end as usize) + 2];
    let s = start as usize;
    if s + bytes.len() > buf.len() { return Err("bytes do not fit in start/end range".into()); }
    buf[s..s+bytes.len()].copy_from_slice(&bytes);
    let name = get_opt(args, "--name").unwrap_or_else(|| "candidate".into());
    Ok((buf, start, end, name))
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 || get_flag(&args, "--help") || get_flag(&args, "-h") {
        println!("{}", usage());
        return;
    }
    let cmd = args[1].as_str();
    let res = (|| -> Result<String, String> {
        match cmd {
            "decode" => {
                let (buf, start, end, name) = load_input(&args)?;
                let decoded = decoder::decode_range(&buf, start, end).map_err(|e| e.to_string())?;
                let irp = ir::lower(&decoded).map_err(|e| e.to_string())?;
                let mut out = String::new();
                out.push_str(&format!("decoded {} instructions ({}, 0x{:04X}..0x{:04X})\n", decoded.len(), name, start, end));
                for d in &decoded {
                    out.push_str(&format!("  0x{:04X} len={} bytes={:02X?} {:?}\n", d.offset, d.len, d.bytes, d.instr));
                }
                out.push_str("ir:\n");
                for i in &irp.instrs {
                    out.push_str(&format!("  0x{:04X}: {:?}\n", i.source_offset, i.op));
                }
                Ok(out)
            }
            "emit-c" => {
                let (buf, start, end, name) = load_input(&args)?;
                let decoded = decoder::decode_range(&buf, start, end).map_err(|e| e.to_string())?;
                let irp = ir::lower(&decoded).map_err(|e| e.to_string())?;
                let opts = codegen_c::CodegenOptions { function_name: name, entry_offset: start, allow_call_failfast_stub: get_flag(&args, "--allow-call-stub"), emit_real_calls: get_flag(&args, "--emit-real-calls") };
                codegen_c::generate_c(&irp, &opts).map_err(|e| e.to_string())
            }
            "emit-aarch64" => {
                let (buf, start, end, name) = load_input(&args)?;
                let decoded = decoder::decode_range(&buf, start, end).map_err(|e| e.to_string())?;
                let irp = ir::lower(&decoded).map_err(|e| e.to_string())?;
                let opts = codegen_aarch64::AArch64Options { function_name: name, entry_offset: start, allow_call_failfast_stub: get_flag(&args, "--allow-call-stub") };
                codegen_aarch64::generate_aarch64(&irp, &opts).map_err(|e| e.to_string())
            }
            "emit-c-discovered" => {
                let exe = get_opt(&args, "--exe").ok_or("missing --exe <path>")?;
                let out_path = get_opt(&args, "--out");
                let data = std::fs::read(&exe).map_err(|e| format!("read exe: {e}"))?;
                let (info, load) = mz::load_image(&data).map_err(|e| e.to_string())?;
                let mut roots: Vec<discovery::Root> = Vec::new();
                let entry_address = address::CodeAddress::new(info.cs, info.ip);
                let entry = entry_address.linear_load_offset();
                if entry <= 0xFFFF { roots.push(discovery::Root{ offset: entry as u16, provenance: format!("mz_entry_csip_{:04X}:{:04X}", info.cs, info.ip) }); }
                let mut i = 2;
                while i < args.len() {
                    if args[i] == "--root" && i+1 < args.len() { roots.push(discovery::Root{ offset: parse_u16(&args[i+1])?, provenance: format!("cli_root_{}", args[i+1]) }); i+=2; continue; }
                    i += 1;
                }
                if roots.is_empty() { return Err("no in-range roots".into()); }
                let d = discovery::discover(&load, &roots);
                // Emit all discovered instructions (including overlap entries). Overlaps are real x86
                // control-flow targets in this binary; skipping them would create missing labels.
                let decoded: Vec<decoder::DecodedInstr> = d.instructions.values().cloned().collect();
                let irp = ir::lower(&decoded).map_err(|e| e.to_string())?;
                let opts = codegen_c::CodegenOptions { function_name: "discovered_entry".to_string(), entry_offset: roots[0].offset, allow_call_failfast_stub: get_flag(&args, "--allow-call-stub"), emit_real_calls: get_flag(&args, "--emit-real-calls") };
                let c = codegen_c::generate_c(&irp, &opts).map_err(|e| e.to_string())?;
                if let Some(pth) = out_path {
                    std::fs::write(&pth, &c).map_err(|e| format!("write {pth}: {e}"))?;
                    Ok(format!("EMIT_OK discovered_instructions={} emitted={} entry=0x{:04X} out={}\n", d.instructions.len(), decoded.len(), roots[0].offset, pth))
                } else {
                    Ok(c)
                }
            }
            "discover" => {
                let exe = get_opt(&args, "--exe").ok_or("missing --exe <path>")?;
                let data = std::fs::read(&exe).map_err(|e| format!("read exe: {e}"))?;
                let (info, load) = mz::load_image(&data).map_err(|e| e.to_string())?;
                let mut roots: Vec<discovery::Root> = Vec::new();
                // default root: MZ entry point linear in load image
                let entry_address = address::CodeAddress::new(info.cs, info.ip);
                let entry = entry_address.linear_load_offset();
                if entry <= 0xFFFF { roots.push(discovery::Root{ offset: entry as u16, provenance: format!("mz_entry_csip_{:04X}:{:04X}", info.cs, info.ip) }); }
                // optional extra roots
                let mut i = 0usize;
                while i < args.len() {
                    if args[i] == "--root" && i+1 < args.len() { roots.push(discovery::Root{ offset: parse_u16(&args[i+1])?, provenance: format!("cli_root_{}", args[i+1]) }); i+=2; continue; }
                    i+=1;
                }
                if roots.is_empty() { return Err("no roots".into()); }
                let d = discovery::discover(&load, &roots);
                let mut covered = std::collections::BTreeSet::new();
                for ins in d.instructions.values() { for b in 0..ins.len { covered.insert(ins.offset.wrapping_add(b)); } }
                let mut out = String::new();
                out.push_str(&format!("MZ header_size=0x{:X} cs:ip={:04X}:{:04X} ss:sp={:04X}:{:04X} load_size=0x{:X}\n", info.header_size, info.cs, info.ip, info.ss, info.sp, load.len()));
                out.push_str(&format!("relocations={} address_model=u16 load_tail_unaddressable=0x{:X}\n", info.reloc_count, load.len().saturating_sub(0x1_0000)));
                out.push_str(&format!("roots={} instructions={} covered_bytes={} edges={} failures={} overlaps={} unresolved_indirect={}\n",
                    d.roots.len(), d.instructions.len(), covered.len(), d.edges.len(), d.failures.len(), d.overlaps.len(), d.unresolved_indirect.len()));
                out.push_str("failures_first:\n");
                for f in d.failures.iter().take(30) {
                    out.push_str(&format!("  0x{:04X} byte=0x{:02X} {}\n", f.offset, f.byte, f.reason));
                }
                out.push_str("roots:\n");
                for r in &d.roots { out.push_str(&format!("  0x{:04X} {}\n", r.offset, r.provenance)); }
                Ok(out)
            }
            _ => Err(format!("unknown command '{cmd}'\n\n{}", usage())),
        }
    })();
    match res {
        Ok(s) => print!("{s}"),
        Err(e) => { eprintln!("ERROR: {e}"); std::process::exit(1); }
    }
}



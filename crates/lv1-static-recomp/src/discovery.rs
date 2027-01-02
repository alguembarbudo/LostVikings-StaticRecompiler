//! Read-only recursive direct-control-flow discovery over a supplied load image.
//! This is deliberately not a full x86 disassembler: unknown opcodes and indirect
//! transfers remain explicit decode failures rather than guessed instruction lengths.
use crate::decoder::{self, Instr};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Root { pub offset: u16, pub provenance: String }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edge {
    pub source: u16,
    pub target: u16,
    pub kind: EdgeKind,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdgeKind { Fallthrough, ConditionalTaken, DirectCall, CallContinuation }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodeFailure {
    pub offset: u16,
    pub byte: u8,
    pub reason: String,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Overlap {
    pub first: u16,
    pub second: u16,
    pub byte_offset: u16,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Discovery {
    pub roots: Vec<Root>,
    pub instructions: BTreeMap<u16, decoder::DecodedInstr>,
    pub edges: Vec<Edge>,
    pub failures: Vec<DecodeFailure>,
    pub overlaps: Vec<Overlap>,
    pub unresolved_indirect: Vec<u16>,
}

fn end(ins: &decoder::DecodedInstr) -> u32 {
    ins.offset as u32 + ins.len as u32
}

fn enumerate_known_indirect_table_targets(image: &[u8], pc: u16) -> Option<Vec<u16>> {
    // Evidence-based only: fixed PCs from unresolved_indirect sites.
    // DGROUP DS=0x184E (MZ audit / DS-init audit). Targets are 16-bit near code offsets
    // read from the static EXE load image. Bounds capped + decode-validated.
    // Not a full call graph proof; only these evidenced dispatch sites.
    let (disp_u16, max_entries): (u16, usize) = match pc {
        0x0890 => (0x2BA6, 6),      // CALL [SI+2BA6], akawolf off_2B086[si], 6 entries then zeros
        0x2FFB | 0x3009 => (0x86E0, 30), // CALL [BX+86E0], akawolf off_30BC0[bx], 30 entries
        0x309B => (0x86E6, 27),     // CALL [DI+86E6], same off_30BC0 table (offset +6 bytes = index 3..29)
        0x42B0 | 0x5591 => (0x87CC, 200), // CALL [SI+87CC], akawolf off_30CAC[si], large table; capped+decode-validated
        0x4465 | 0x447F | 0x44A5 | 0x44CB | 0x44E5 | 0x4507 | 0x4FE8 | 0x5186 | 0x51B4 | 0x51EE | 0x5228 => (0x87AE, 200), // JMP [SI+87AE], same DS table region as off_30CAC
        0x547A => (0x87B8, 200),    // JMP [SI+87B8], same DS table region
        0x54C7 => (0x87C2, 200),    // JMP [SI+87C2], same DS table region
        0x7759 => (0xA37A, 16),      // JMP  [SI+A37A], akawolf off_3285A[si], 16 entries then zeros
        _ => return None,
    };
    let dgroup: u32 = 0x184E; // evidenced by MZ/DS-init audit
    let base = dgroup * 16 + disp_u16 as u32;
    let mut out = Vec::new();
    for i in 0..max_entries {
        let off = base as usize + i * 2;
        if off + 2 > image.len() { break; }
        let val = u16::from_le_bytes([image[off], image[off + 1]]);
        if val == 0 || (val as usize) >= image.len() { break; }
        if crate::decoder::decode_one(image, val).is_ok() {
            out.push(val);
        } else {
            break;
        }
    }
    if out.is_empty() { None } else { Some(out) }
}

/// Discover reachable instructions from evidence-backed roots. Calls enqueue
/// their direct target and continue at return_ip; conditional branches enqueue
/// both target and fallthrough. RET terminates the current path.
pub fn discover(image: &[u8], roots: &[Root]) -> Discovery {
    let mut result = Discovery {
        roots: roots.to_vec(), instructions: BTreeMap::new(), edges: Vec::new(),
        failures: Vec::new(), overlaps: Vec::new(), unresolved_indirect: Vec::new(),
    };
    let mut queue: VecDeque<u16> = roots.iter().map(|r| r.offset).collect();
    let mut queued: BTreeSet<u16> = queue.iter().copied().collect();
    let mut failed = BTreeSet::new();

    while let Some(mut pc) = queue.pop_front() {
        loop {
            if result.instructions.contains_key(&pc) || failed.contains(&pc) { break; }
            match decoder::decode_one(image, pc) {
                Err(e) => {
                    failed.insert(pc);
                    result.failures.push(DecodeFailure { offset:e.offset, byte:e.byte, reason:e.reason });
                    break;
                }
                Ok(ins) => {
                    let next = pc.wrapping_add(ins.len);
                    let new_start = ins.offset as u32;
                    let new_end = end(&ins);
                    for old in result.instructions.values() {
                        let old_start = old.offset as u32;
                        let old_end = end(old);
                        if new_start < old_end && old_start < new_end && old.offset != ins.offset {
                            let at = new_start.max(old_start) as u16;
                            if !result.overlaps.iter().any(|o| o.first == old.offset && o.second == ins.offset || o.first == ins.offset && o.second == old.offset) {
                                result.overlaps.push(Overlap { first: old.offset.min(ins.offset), second: old.offset.max(ins.offset), byte_offset: at });
                            }
                        }
                    }
                    let flow = ins.instr.clone();
                    result.instructions.insert(pc, ins);
                    match flow {
                        Instr::RetNear | Instr::RetImm16{..} | Instr::RetFar | Instr::RetfImm16{..} | Instr::Iret | Instr::Hlt => break,
                        Instr::IntImm8{..} | Instr::Wait => {
                            // INT/WAIT may return/fall through in real execution (handler/CPU resumes).
                            result.edges.push(Edge{source:pc,target:next,kind:EdgeKind::Fallthrough});
                            pc = next;
                        }
                        Instr::CallFar{off,seg} => {
                            let linear = ((seg as u32) << 4) + (off as u32);
                            if linear <= (u16::MAX as u32) && (linear as usize) < image.len() {
                                let target = linear as u16;
                                result.edges.push(Edge{source:pc,target,kind:EdgeKind::DirectCall});
                                result.edges.push(Edge{source:pc,target:next,kind:EdgeKind::CallContinuation});
                                if queued.insert(target) { queue.push_back(target); }
                                pc = next;
                            } else {
                                result.unresolved_indirect.push(pc);
                                break;
                            }
                        }
                        Instr::CallRm16{..} => {
                            if let Some(targets) = enumerate_known_indirect_table_targets(image, pc) {
                                for t in &targets {
                                    result.edges.push(Edge{source:pc,target:*t,kind:EdgeKind::DirectCall});
                                    if queued.insert(*t) { queue.push_back(*t); }
                                }
                                // indirect call through known table: assume it may return
                                result.edges.push(Edge{source:pc,target:next,kind:EdgeKind::CallContinuation});
                                pc = next;
                            } else {
                                result.unresolved_indirect.push(pc);
                                // unknown callee; the return site is still a call continuation
                                result.edges.push(Edge{source:pc,target:next,kind:EdgeKind::CallContinuation});
                                pc = next;
                            }
                        }
                        Instr::JmpRm16{..} => {
                            if let Some(targets) = enumerate_known_indirect_table_targets(image, pc) {
                                for t in &targets {
                                    result.edges.push(Edge{source:pc,target:*t,kind:EdgeKind::Fallthrough});
                                    if queued.insert(*t) { queue.push_back(*t); }
                                }
                                break;
                            } else {
                                result.unresolved_indirect.push(pc);
                                break;
                            }
                        }
                        Instr::JmpRel8{target,..} | Instr::JmpRel16{target,..} => {
                            result.edges.push(Edge{source:pc,target,kind:EdgeKind::Fallthrough});
                            if queued.insert(target) { queue.push_back(target); }
                            break;
                        }
                        Instr::JzRel8{target,..} | Instr::JneRel8{target,..}
                        | Instr::JcxzRel8{target,..} | Instr::LoopneRel8{target,..} | Instr::LoopeRel8{target,..} | Instr::JccNear16{target,..} | Instr::LoopRel8{target,..} => {
                            result.edges.push(Edge{source:pc,target,kind:EdgeKind::ConditionalTaken});
                            result.edges.push(Edge{source:pc,target:next,kind:EdgeKind::Fallthrough});
                            if queued.insert(target) { queue.push_back(target); }
                            if queued.insert(next) { queue.push_back(next); }
                            break;
                        }
                        Instr::CallRel16{target,return_ip,..} => {
                            result.edges.push(Edge{source:pc,target,kind:EdgeKind::DirectCall});
                            result.edges.push(Edge{source:pc,target:return_ip,kind:EdgeKind::CallContinuation});
                            if queued.insert(target) { queue.push_back(target); }
                            pc = return_ip;
                        }
                        _ => {
                            result.edges.push(Edge{source:pc,target:next,kind:EdgeKind::Fallthrough});
                            pc = next;
                        }
                    }
                    if pc as usize >= image.len() { break; }
                }
            }
        }
    }
    result.edges.sort_by_key(|e| (e.source,e.target,e.kind as u8));
    result.failures.sort_by_key(|e| e.offset);
    result.overlaps.sort_by_key(|o| (o.first,o.second));
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn follows_conditional_and_call_edges_and_stops_at_ret() {
        // 0100: JZ 0105; MOV AX,1; CALL 010A; RET; 010A: RET
        let mut image = vec![0u8; 0x10B];
        image[0x100..].copy_from_slice(&[0x74,0x03,0xB8,0x01,0x00,0xE8,0x02,0x00,0xC3,0x90,0xC3]);
        let d = discover(&image, &[Root{offset:0x0100,provenance:"synthetic entry".into()}]);
        assert!(d.instructions.contains_key(&0x0100));
        assert!(d.instructions.contains_key(&0x0105));
        assert!(d.instructions.contains_key(&0x0108));
        assert!(d.instructions.contains_key(&0x010A));
        assert!(d.edges.iter().any(|e| e.source==0x0105 && e.target==0x010A && e.kind==EdgeKind::DirectCall));
        assert!(d.edges.iter().any(|e| e.source==0x0105 && e.target==0x0108 && e.kind==EdgeKind::CallContinuation));
        assert!(d.failures.is_empty());
    }

    #[test]
    fn reports_decode_failure_without_scanning_past_it() {
        // 0x63 (ARPL) is intentionally unsupported by this decoder
        let image = [0x63u8];
        let d = discover(&image, &[Root{offset:0,provenance:"synthetic".into()}]);
        assert_eq!(d.failures.len(),1);
        assert_eq!(d.failures[0].byte,0x63);
    }

    #[test]
    fn reports_overlapping_instruction_starts_from_distinct_roots() {
        // Root 0 decodes MOV AX,imm16 (3 bytes); root 1 starts in its immediate.
        let image = [0xB8,0xC3,0xC3];
        let d = discover(&image, &[
            Root{offset:0,provenance:"root A".into()},
            Root{offset:1,provenance:"root B".into()},
        ]);
        assert_eq!(d.overlaps.len(),1);
        assert_eq!(d.overlaps[0].byte_offset,1);
    }
}

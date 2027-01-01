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
pub enum EdgeKind { Fallthrough, ConditionalTaken, DirectCall }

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
                        Instr::RetNear | Instr::RetImm16{..} | Instr::RetFar | Instr::RetfImm16{..} | Instr::Iret | Instr::IntImm8{..} | Instr::Wait | Instr::Hlt => break,
                        Instr::CallFar{off,seg} => {
                            let linear = ((seg as u32) << 4) + (off as u32);
                            if linear <= (u16::MAX as u32) && (linear as usize) < image.len() {
                                let target = linear as u16;
                                result.edges.push(Edge{source:pc,target,kind:EdgeKind::DirectCall});
                                result.edges.push(Edge{source:pc,target:next,kind:EdgeKind::Fallthrough});
                                if queued.insert(target) { queue.push_back(target); }
                                pc = next;
                            } else {
                                result.unresolved_indirect.push(pc);
                                break;
                            }
                        }
                        Instr::CallRm16{..} => {
                            result.unresolved_indirect.push(pc);
                            // unknown callee; assume it may return to fallthrough
                            result.edges.push(Edge{source:pc,target:next,kind:EdgeKind::Fallthrough});
                            pc = next;
                        }
                        Instr::JmpRm16{..} => {
                            result.unresolved_indirect.push(pc);
                            break;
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
                            result.edges.push(Edge{source:pc,target:return_ip,kind:EdgeKind::Fallthrough});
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

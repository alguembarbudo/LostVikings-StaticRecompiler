import unittest
from recomp16 import decode_one,decode_block,emit_c
class Tests(unittest.TestCase):
 def test_mov(self):self.assertEqual(decode_one(bytes.fromhex("B8 34 12")).args,(0x1234,))
 def test_jz(self):self.assertEqual(decode_one(bytes.fromhex("74 06"),0x100).args,(0x108,))
 def test_ret(self):self.assertEqual(decode_one(bytes.fromhex("C3")).op,"ret")
 def test_load_store(self):
  self.assertEqual(decode_one(bytes.fromhex("A1 DA 86")).args,(0x86DA,))
  self.assertEqual(decode_one(bytes.fromhex("A3 B6 03")).args,(0x03B6,))
 def test_logic(self):self.assertEqual(decode_one(bytes.fromhex("25 FF FF")).op,"and_imm")
 def test_direct_memory_ops(self):
  self.assertEqual(decode_one(bytes.fromhex("F7 06 DA 86 FF FF")).args,(0x86DA,0xFFFF))
  self.assertEqual(decode_one(bytes.fromhex("0B 06 DE 86")).op,"or_ax_mem")
  self.assertEqual(decode_one(bytes.fromhex("33 06 BA 03")).op,"xor_ax_mem")
  self.assertEqual(decode_one(bytes.fromhex("23 06 B6 03")).op,"and_ax_mem")
 def test_unknown(self):
  with self.assertRaises(ValueError):decode_one(bytes.fromhex("90"))
 def test_emits_guest_memory_and_cfg(self):
  c=emit_c(decode_block(bytes.fromhex("74 03 B8 01 00 C3")))
  self.assertIn("if(s->zf)goto L_0005",c)
  self.assertIn("s->ax=0x0001",c)\n  self.assertIn("logic16(s,s->ax)",c)
 def test_branch_target_must_be_decoded(self):
  with self.assertRaises(ValueError):emit_c(decode_block(bytes.fromhex("74 20 B8 01 00 C3")))
 def test_reference_semantics_and_even_parity(self):\n  s=State16(ax=0x8001);step(s,decode_one(bytes.fromhex("25 FF FF")))\n  self.assertEqual((s.ax,s.zf,s.sf,s.pf,s.cf,s.of),(0x8001,0,1,1,0,0))\n  s.ax=0;step(s,decode_one(bytes.fromhex("0D 00 00")))\n  self.assertEqual((s.zf,s.sf,s.pf),(1,0,1))\n def test_reference_word_wrap(self):\n  s=State16();write16(s,0xFFFF,0xBEEF);self.assertEqual(read16(s,0xFFFF),0xBEEF)\n def test_logical_flag_helper(self):\n  c=emit_c([decode_one(bytes.fromhex("25 FF FF"))])\n  self.assertIn("s->sf=(v>>15)&1",c)\n  self.assertIn("s->cf=0;s->of=0",c)\n def test_call_failfast(self):
  with self.assertRaises(ValueError):emit_c([decode_one(bytes.fromhex("E8 00 00"))])
 def test_branch_codegen(self):
  c=emit_c(decode_block(bytes.fromhex("EB 01 C3 C3")))
  self.assertIn("goto L_0003",c)
if __name__=="__main__":unittest.main()

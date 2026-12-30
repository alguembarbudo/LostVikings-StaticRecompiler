import unittest
from recomp16 import decode_one,decode_block,emit_c
class Tests(unittest.TestCase):
 def test_mov(self): self.assertEqual(decode_one(bytes.fromhex("B8 34 12")).args,(0x1234,))
 def test_jz_target(self): self.assertEqual(decode_one(bytes.fromhex("74 06"),0x100).args,(0x108,))
 def test_ret(self): self.assertEqual(decode_one(bytes.fromhex("C3")).op,"ret")
 def test_load_store(self):
  self.assertEqual(decode_one(bytes.fromhex("A1 DA 86")).args,(0x86DA,))
  self.assertEqual(decode_one(bytes.fromhex("A3 B6 03")).args,(0x03B6,))
 def test_logic(self): self.assertEqual(decode_one(bytes.fromhex("25 FF FF")).op,"and_imm")
 def test_fail_closed(self):
  with self.assertRaises(ValueError): decode_one(bytes.fromhex("90"))
 def test_emitter_guest_mem(self):
  c=emit_c(decode_block(bytes.fromhex("A1 DA 86 A3 B6 03 C3")))
  self.assertIn("rd(s,0x86DA)",c);self.assertIn("wr(s,0x03B6,s->ax)",c)
 def test_branch_codegen_rejected(self):
  with self.assertRaises(ValueError):emit_c([decode_one(bytes.fromhex("74 00"))])
if __name__=="__main__":unittest.main()

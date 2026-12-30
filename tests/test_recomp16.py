import unittest
from recomp16 import decode_one, decode_block, emit_c

class DecoderTests(unittest.TestCase):
    def test_mov_ax_imm16(self):
        x = decode_one(bytes.fromhex("B8 34 12"))
        self.assertEqual((x.op, x.args, x.size), ("mov_ax_imm", (0x1234,), 3))
    def test_jz_target_relative_to_next_ip(self):
        x = decode_one(bytes.fromhex("74 06"), 0x100)
        self.assertEqual(x.args, (0x108,))
    def test_ret(self):
        self.assertEqual(decode_one(bytes.fromhex("C3")).op, "ret")
    def test_unknown_fails_closed(self):
        with self.assertRaises(ValueError):
            decode_one(bytes.fromhex("90"))
    def test_codegen_emits_native_c(self):
        c = emit_c(decode_block(bytes.fromhex("B8 34 12 C3")))
        self.assertIn("s->ax = 0x1234;", c)
        self.assertIn("s->sp + 2", c)
    def test_codegen_rejects_unimplemented_branch(self):
        with self.assertRaises(ValueError):
            emit_c([decode_one(bytes.fromhex("74 00"))])

if __name__ == "__main__":
    unittest.main()

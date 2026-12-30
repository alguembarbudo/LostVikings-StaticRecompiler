# Static Recompiler — executable prototype

This branch now includes a small fail-fast x86-16 AOT frontend and C emitter:
`src/recomp16.py`. It is a host-side compiler prototype that emits C for a
narrow tested instruction subset; it is **not yet a game build, complete
Candidate A translation, Switch NRO, or validated runtime**.

## Run
```sh
python -m unittest discover -s tests -v
python src/recomp16.py sample.bin -o translated.c
cc -c translated.c -o translated.o
```

The frontend currently recognizes MOV AX,imm16, JZ rel8, JMP rel8 and RET.
The emitter supports MOV AX,imm16 and RET only; other decoded operations
fail-fast. Segment memory, calls, flags, and runtime ABI remain explicit
implementation work. Do not use the emitted RET until the caller provides a
valid guest stack mapping.

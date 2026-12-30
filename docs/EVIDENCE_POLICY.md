# Evidence policy

## Binary handling
- Original executables/data are **not** committed.
- Store only: path provenance note (local), size, MD5/SHA-256, magic/header fields, selected offsets/bytes needed for analysis, and reproducible commands.

## Confidence labels
- **Direct evidence:** observed from bytes/hashes/tool output.
- **Documentary evidence:** stated by project docs/upstream README/release notes.
- **Hypothesis:** plausible but not confirmed; must include a validation step.

## PoC gate (required before lifter/backend work)
1. Target binary identified with hash/format/entry.
2. Small function with provable bounds selected.
3. Input/output/state oracle defined.
4. Decode -> IR -> ARM64 -> build -> run -> compare passes.

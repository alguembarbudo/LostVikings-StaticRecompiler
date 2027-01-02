param()
$ErrorActionPreference = "Continue"
$PSNativeCommandUseErrorActionPreference = $false
$root = Split-Path -Parent $PSScriptRoot
if (-not $root) { $root = (Get-Location).Path }
Set-Location $root
New-Item -ItemType Directory -Force -Path out | Out-Null

Write-Host "== generate C =="
cargo run -q -p lv1-static-recomp -- emit-c --candidate-a --allow-call-stub | Set-Content -Encoding UTF8 out/generated_candidate_a.c
cargo run -q -p lv1-static-recomp -- emit-c --candidate-b | Set-Content -Encoding UTF8 out/generated_candidate_b.c
cargo run -q -p lv1-static-recomp -- emit-c --candidate-c | Set-Content -Encoding UTF8 out/generated_candidate_c.c
cargo run -q -p lv1-static-recomp -- emit-c --candidate-d | Set-Content -Encoding UTF8 out/generated_candidate_d.c
cargo run -q -p lv1-static-recomp -- emit-c --candidate-e | Set-Content -Encoding UTF8 out/generated_candidate_e.c
cargo run -q -p lv1-static-recomp -- emit-c --candidate-f | Set-Content -Encoding UTF8 out/generated_candidate_f.c
cargo run -q -p lv1-static-recomp -- emit-c --candidate-g | Set-Content -Encoding UTF8 out/generated_candidate_g.c
cargo run -q -p lv1-static-recomp -- emit-c --candidate-h | Set-Content -Encoding UTF8 out/generated_candidate_h.c
cargo run -q -p lv1-static-recomp -- emit-c --candidate-i | Set-Content -Encoding UTF8 out/generated_candidate_i.c
cargo run -q -p lv1-static-recomp -- emit-c --candidate-j | Set-Content -Encoding UTF8 out/generated_candidate_j.c
cargo run -q -p lv1-static-recomp -- emit-c --candidate-k | Set-Content -Encoding UTF8 out/generated_candidate_k.c
cargo run -q -p lv1-static-recomp -- emit-c --bytes-hex "F8 F9 FA FB C3" --start 0x0100 --end 0x0104 --name candidate_flags | Set-Content -Encoding UTF8 out/generated_candidate_flags.c
cargo run -q -p lv1-static-recomp -- emit-c --bytes-hex "BA 01 02 8B 0E AA 00 89 0E AC 00 8B D9 8B C3 C3" --start 0x100 --end 0x10F --name cand_regs | Set-Content -Encoding UTF8 out/generated_cand_regs.c
cargo run -q -p lv1-static-recomp -- emit-c --bytes-hex "BA 01 02 B8 AA 00 EE EC C3" --start 0x100 --end 0x108 --name cand_io | Set-Content -Encoding UTF8 out/generated_cand_io.c
cargo run -q -p lv1-static-recomp -- emit-c --bytes-hex "B8 00 20 8E E0 B8 00 30 8E E8 8C E0 A3 00 40 8C E8 A3 02 40 BB 34 12 64 C7 07 EF BE 64 8B 07 65 C7 07 5A A5 65 8B 07 0F A0 B8 00 00 8E E0 0F A1 0F A8 B8 00 00 8E E8 0F A9 BA 01 02 B0 FF EE EC C3" --start 0x0100 --end 0x0140 --name candidate_fs_gs_io | Set-Content -Encoding UTF8 out/generated_fs_gs_io.c

Write-Host "== host compile+run differential =="
$mingw = "C:\devkitPro\msys2\mingw64\bin\gcc.exe"
$env:PATH = "C:\devkitPro\msys2\mingw64\bin;C:\devkitPro\msys2\usr\bin;" + $env:PATH
if (!(Test-Path $mingw)) { throw "mingw gcc not found: $mingw" }
& $mingw -O2 -Wall -Wextra -std=c11 -Iruntime -Iout tests/differential/test_candidate_a.c out/generated_candidate_a.c -o out/test_candidate_a_host.exe
if ($LASTEXITCODE -ne 0) { throw "host compile failed (candidate A)" }
& .\out\test_candidate_a_host.exe
if ($LASTEXITCODE -ne 0) { throw "host differential tests failed (candidate A)" }
& $mingw -O2 -Wall -Wextra -std=c11 -Iruntime -Iout tests/differential/test_candidate_b.c out/generated_candidate_b.c -o out/test_candidate_b_host.exe
if ($LASTEXITCODE -ne 0) { throw "host compile failed (candidate B)" }
& .\out\test_candidate_b_host.exe
if ($LASTEXITCODE -ne 0) { throw "host differential tests failed (candidate B)" }
& $mingw -O2 -Wall -Wextra -std=c11 -Iruntime -Iout tests/differential/test_candidate_pure_init.c out/generated_candidate_c.c out/generated_candidate_d.c out/generated_candidate_e.c out/generated_candidate_f.c out/generated_candidate_g.c out/generated_candidate_h.c out/generated_candidate_i.c out/generated_candidate_j.c out/generated_candidate_k.c -o out/test_candidate_pure_init_host.exe
if ($LASTEXITCODE -ne 0) { throw "host compile failed (pure init candidates)" }
& .\out\test_candidate_pure_init_host.exe
if ($LASTEXITCODE -ne 0) { throw "host differential tests failed (pure init candidates)" }
& $mingw -O2 -Wall -Wextra -std=c11 -Iruntime -Iout tests/differential/test_candidate_flags.c out/generated_candidate_flags.c -o out/test_candidate_flags_host.exe
if ($LASTEXITCODE -ne 0) { throw "host compile failed (flags/irq hook)" }
& .\out\test_candidate_flags_host.exe
if ($LASTEXITCODE -ne 0) { throw "host differential tests failed (flags/irq hook)" }
& $mingw -O2 -Wall -Wextra -std=c11 -Iruntime -Iout tests/differential/test_candidate_regs.c out/generated_cand_regs.c -o out/test_candidate_regs_host.exe
if ($LASTEXITCODE -ne 0) { throw "host compile failed (regs)" }
& .\out\test_candidate_regs_host.exe
if ($LASTEXITCODE -ne 0) { throw "host differential tests failed (regs)" }
& $mingw -O2 -Wall -Wextra -std=c11 -Iruntime -Iout tests/differential/test_candidate_io.c out/generated_cand_io.c -o out/test_candidate_io_host.exe
if ($LASTEXITCODE -ne 0) { throw "host compile failed (io)" }
& .\out\test_candidate_io_host.exe

Write-Host "== FS/GS segment ops + scripted 0x201 I/O differential =="
& $mingw -O2 -Wall -Wextra -Werror -std=c11 -Iruntime -Iout tests/differential/test_runtime_fs_gs_io.c out/generated_fs_gs_io.c -o out/test_runtime_fs_gs_io_host.exe
if ($LASTEXITCODE -ne 0) { throw "host compile failed (FS/GS + 0x201)" }
& .\out\test_runtime_fs_gs_io_host.exe
if ($LASTEXITCODE -ne 0) { throw "FS/GS + 0x201 differential tests failed" }

if ($LASTEXITCODE -ne 0) { throw "host differential tests failed (io)" }

& $mingw -O2 -Wall -Wextra -std=c11 -Iruntime -Iout tests/differential/test_candidate_79fb.c out/generated_candidate_79fb.c -o out/test_candidate_79fb_host.exe
if ($LASTEXITCODE -ne 0) { throw "host compile failed (79fb)" }
& .\out\test_candidate_79fb_host.exe
if ($LASTEXITCODE -ne 0) { throw "host differential tests failed (79fb)" }

Write-Host "== guest runtime helper tests =="
& $mingw -O2 -Wall -Wextra -Werror -std=c11 -Iruntime tests/runtime/test_guest_rt.c -o out/test_guest_rt_host.exe
if ($LASTEXITCODE -ne 0) { throw "guest runtime host compile failed" }
& .\out\test_guest_rt_host.exe
if ($LASTEXITCODE -ne 0) { throw "guest runtime tests failed" }

Write-Host "== scripted I/O and interrupt helper tests =="
& $mingw -O2 -Wall -Wextra -Werror -std=c11 -Iruntime tests/runtime/test_guest_io.c -o out/test_guest_io_host.exe
if ($LASTEXITCODE -ne 0) { throw "guest I/O helper host compile failed" }
& .\out\test_guest_io_host.exe
if ($LASTEXITCODE -ne 0) { throw "guest I/O helper tests failed" }

Write-Host "== aarch64 compile (objects only) =="
$a64 = "C:\devkitPro\devkitA64\bin\aarch64-none-elf-gcc.exe"
if (!(Test-Path $a64)) { throw "aarch64 gcc not found: $a64" }
& $a64 -O2 -Wall -Wextra -std=c11 -Iruntime -Iout -c out/generated_candidate_a.c -o out/generated_candidate_a.aarch64.o
if ($LASTEXITCODE -ne 0) { throw "aarch64 generated C compile failed (candidate A)" }
& $a64 -O2 -Wall -Wextra -std=c11 -Iruntime -Iout -c out/generated_candidate_b.c -o out/generated_candidate_b.aarch64.o
if ($LASTEXITCODE -ne 0) { throw "aarch64 generated C compile failed (candidate B)" }
& $a64 -O2 -Wall -Wextra -std=c11 -Iruntime -Iout -c out/generated_candidate_c.c -o out/generated_candidate_c.aarch64.o
if ($LASTEXITCODE -ne 0) { throw "aarch64 generated C compile failed (candidate C)" }
& $a64 -O2 -Wall -Wextra -std=c11 -Iruntime -Iout -c out/generated_candidate_d.c -o out/generated_candidate_d.aarch64.o
if ($LASTEXITCODE -ne 0) { throw "aarch64 generated C compile failed (candidate D)" }
& $a64 -O2 -Wall -Wextra -std=c11 -Iruntime -Iout -c out/generated_candidate_e.c -o out/generated_candidate_e.aarch64.o
if ($LASTEXITCODE -ne 0) { throw "aarch64 generated C compile failed (candidate E)" }
& $a64 -O2 -Wall -Wextra -std=c11 -Iruntime -Iout -c out/generated_candidate_f.c -o out/generated_candidate_f.aarch64.o
if ($LASTEXITCODE -ne 0) { throw "aarch64 generated C compile failed (candidate F)" }
& $a64 -O2 -Wall -Wextra -std=c11 -Iruntime -Iout -c out/generated_candidate_g.c -o out/generated_candidate_g.aarch64.o
if ($LASTEXITCODE -ne 0) { throw "aarch64 generated C compile failed (candidate G)" }
& $a64 -O2 -Wall -Wextra -std=c11 -Iruntime -Iout -c out/generated_candidate_h.c -o out/generated_candidate_h.aarch64.o
if ($LASTEXITCODE -ne 0) { throw "aarch64 generated C compile failed (candidate H)" }
& $a64 -O2 -Wall -Wextra -std=c11 -Iruntime -Iout -c out/generated_candidate_i.c -o out/generated_candidate_i.aarch64.o
if ($LASTEXITCODE -ne 0) { throw "aarch64 generated C compile failed (candidate I)" }
& $a64 -O2 -Wall -Wextra -std=c11 -Iruntime -Iout -c out/generated_candidate_j.c -o out/generated_candidate_j.aarch64.o
if ($LASTEXITCODE -ne 0) { throw "aarch64 generated C compile failed (candidate J)" }
& $a64 -O2 -Wall -Wextra -std=c11 -Iruntime -Iout -c out/generated_candidate_k.c -o out/generated_candidate_k.aarch64.o
if ($LASTEXITCODE -ne 0) { throw "aarch64 generated C compile failed (candidate K)" }
& $a64 -O2 -Wall -Wextra -std=c11 -Iruntime -Iout -c out/generated_candidate_flags.c -o out/generated_candidate_flags.aarch64.o
if ($LASTEXITCODE -ne 0) { throw "aarch64 generated C compile failed (flags)" }
& $a64 -O2 -Wall -Wextra -std=c11 -Iruntime -Iout -c out/generated_cand_regs.c -o out/generated_cand_regs.aarch64.o
if ($LASTEXITCODE -ne 0) { throw "aarch64 generated C compile failed (regs)" }
& $a64 -O2 -Wall -Wextra -std=c11 -Iruntime -Iout -c out/generated_cand_io.c -o out/generated_cand_io.aarch64.o

& $a64 -O2 -Wall -Wextra -Werror -std=c11 -Iruntime -Iout -c out/generated_fs_gs_io.c -o out/generated_fs_gs_io.aarch64.o
if ($LASTEXITCODE -ne 0) { throw "AArch64 generated C compile failed (FS/GS + 0x201)" }
& $a64 -O2 -Wall -Wextra -Werror -std=c11 -Iruntime -c tests/differential/test_runtime_fs_gs_io.c -o out/test_runtime_fs_gs_io.aarch64.o
if ($LASTEXITCODE -ne 0) { throw "AArch64 FS/GS + 0x201 test compile failed" }

if ($LASTEXITCODE -ne 0) { throw "aarch64 generated C compile failed (io)" }

& $a64 -O2 -Wall -Wextra -std=c11 -Iruntime -Iout -c out/generated_candidate_79fb.c -o out/generated_candidate_79fb.aarch64.o
if ($LASTEXITCODE -ne 0) { throw "aarch64 generated C compile failed (79fb)" }
& $a64 -O2 -Wall -Wextra -Werror -std=c11 -Iruntime -c tests/runtime/test_guest_rt.c -o out/test_guest_rt.aarch64.o
if ($LASTEXITCODE -ne 0) { throw "aarch64 runtime helper compile failed" }
& $a64 -O2 -Wall -Wextra -Werror -std=c11 -Iruntime -c tests/runtime/test_guest_io.c -o out/test_guest_io.aarch64.o
if ($LASTEXITCODE -ne 0) { throw "guest I/O helper AArch64 compile failed" }
Write-Host "AARCH64_OBJECTS_OK"

if ($env:LV1_EXE) {
    Write-Host "== golden decode verify =="
    python scripts/verify_candidate_a_decode.py $env:LV1_EXE
    if ($LASTEXITCODE -ne 0) { throw "golden decode verification failed" }
    Write-Host "== MZ load map verify =="
    python scripts/verify_lv1_mz_load_map.py $env:LV1_EXE
    if ($LASTEXITCODE -ne 0) { throw "MZ load map verification failed" }
    Write-Host "== DS init audit verify =="
    python scripts/verify_lv1_ds_init_audit.py $env:LV1_EXE
    if ($LASTEXITCODE -ne 0) { throw "DS init audit verification failed" }
    Write-Host "== CALL 0x2EF8 / port 0x201 contract verify =="
    python scripts/verify_lv1_call_2ef8_port201.py $env:LV1_EXE
    if ($LASTEXITCODE -ne 0) { throw "CALL 0x2EF8 port 0x201 contract verification failed" }
    Write-Host "== CALL 0x2EF8 / port 0x201 verifier negative selftest =="
    python scripts/verify_lv1_call_2ef8_port201.py --selftest $env:LV1_EXE | Select-String -Pattern "SELFTEST_OK|SELFTEST FAIL"
    if ($LASTEXITCODE -ne 0) { throw "CALL 0x2EF8 port 0x201 verifier selftest failed" }
}


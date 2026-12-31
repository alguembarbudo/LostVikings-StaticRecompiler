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
}


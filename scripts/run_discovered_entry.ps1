[CmdletBinding()]
param(
    [string]$ExePath = $env:LV1_EXE,
    [ValidateRange(16, 57344)]
    [int]$LoadSegment = 0x1000,
    [ValidateRange(1, 3600)]
    [int]$TimeoutSeconds = 45,
    [string]$Io201Hex = $env:LV1_IO201_HEX,
    [string]$Compiler = $env:CC
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$exeArgument = $ExePath
if ([string]::IsNullOrWhiteSpace($exeArgument)) {
    throw "Set LV1_EXE or pass -ExePath <path-to-VIKINGS.EXE>."
}
$resolvedExe = (Resolve-Path -LiteralPath $exeArgument -ErrorAction Stop).Path
Set-Location $root
if (!(Test-Path -LiteralPath $resolvedExe -PathType Leaf)) {
    throw "EXE not found: $resolvedExe"
}
if ($Io201Hex -and $Io201Hex -notmatch '^[0-9A-Fa-f,\s:-]+$') {
    throw "Io201Hex accepts only hex digits, commas, spaces, or colons."
}
if ([string]::IsNullOrWhiteSpace($Compiler)) {
    $gcc = Get-Command gcc -ErrorAction SilentlyContinue
    if (-not $gcc) { throw "gcc not found; set CC to a C compiler executable." }
    $Compiler = $gcc.Source
}
$compilerCommand = Get-Command $Compiler -ErrorAction Stop
$compilerPath = $compilerCommand.Source

$outDir = Join-Path $root "out"
New-Item -ItemType Directory -Force -Path $outDir | Out-Null
$generatedC = Join-Path $outDir "generated_discovered_entry.c"
$runnerExe = Join-Path $outDir "run_discovered_entry.exe"
$runnerSource = Join-Path $root "tests\differential\run_discovered_entry.c"
$stdoutLog = Join-Path $outDir "discovered_entry.stdout.log"
$stderrLog = Join-Path $outDir "discovered_entry.stderr.log"

Write-Host "== emit discovered entry (real calls) =="
& cargo run -q -p lv1-static-recomp -- emit-c-discovered --exe $resolvedExe --out $generatedC --emit-real-calls
if ($LASTEXITCODE -ne 0) { throw "emit-c-discovered failed with exit code $LASTEXITCODE" }

Write-Host "== compile host runner =="
& $compilerPath -O2 -Wall -Wextra -std=c11 -Iruntime -Iout $generatedC $runnerSource -o $runnerExe
if ($LASTEXITCODE -ne 0) { throw "discovered-entry host compile failed with exit code $LASTEXITCODE" }

$samples = if ([string]::IsNullOrWhiteSpace($Io201Hex)) { "-" } else { $Io201Hex }
$argumentLine = '"' + $resolvedExe + '" ' + ('0x{0:X4}' -f $LoadSegment) + ' "' + $samples + '"'
Write-Host "== execute discovered entry (timeout $($TimeoutSeconds)s) =="
$process = Start-Process -FilePath $runnerExe -ArgumentList $argumentLine -WorkingDirectory $root -PassThru -NoNewWindow -RedirectStandardOutput $stdoutLog -RedirectStandardError $stderrLog
$finished = $process.WaitForExit($TimeoutSeconds * 1000)
if (-not $finished) {
    Stop-Process -Id $process.Id -Force -ErrorAction SilentlyContinue
    $process.WaitForExit()
}
$process.Refresh()
$exitCode = $process.ExitCode
if (Test-Path -LiteralPath $stdoutLog) { Get-Content -LiteralPath $stdoutLog }
if (Test-Path -LiteralPath $stderrLog) { Get-Content -LiteralPath $stderrLog | ForEach-Object { Write-Error $_ -ErrorAction Continue } }
if (-not $finished) {
    throw "discovered-entry timed out after $($TimeoutSeconds)s; partial logs are in out/."
}
if ($null -eq $exitCode) { $exitCode = -1 }
if ($exitCode -ne 0) {
    throw "discovered-entry stopped with status $exitCode; inspect out/discovered_entry.stdout.log."
}
Write-Host "DISCOVERED_ENTRY_PASS"

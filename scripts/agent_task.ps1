param(
  [Parameter(Mandatory=$true)][ValidateSet('claim','validate','handoff-template')][string]$Action,
  [Parameter(Mandatory=$true)][string]$Task,
  [string]$Agent = $env:USERNAME,
  [string]$Base = 'feat/guest-state-segmented-runtime'
)

$ErrorActionPreference = 'Stop'
$repo = (git rev-parse --show-toplevel).Trim()
$lock = Join-Path $repo "docs/locks/$Task.lock"
$branch = "agent/$Agent-$Task"
$wt = Join-Path (Split-Path $repo -Parent) "wt-$Task"

switch ($Action) {
  'claim' {
    if (Test-Path $lock) { throw "Lock already exists: $lock" }
    New-Item -ItemType Directory -Force -Path (Split-Path $lock -Parent) | Out-Null
    @(
      "task: $Task",
      "agent: $Agent",
      "date: $(Get-Date -Format o)",
      "branch: $branch",
      "base: $Base",
      "scope: <fill: allowed files>"
    ) | Set-Content -Encoding UTF8 $lock
    git add -- "docs/locks/$Task.lock"
    git commit -m "chore: lock $Task"
    Write-Host "LOCK_CREATED $lock"
    Write-Host "NEXT: git worktree add $wt -b $branch $Base"
    Write-Host "Then work inside: $wt"
  }
  'validate' {
    cargo test
    if ($LASTEXITCODE -ne 0) { throw "cargo test failed" }
    $script = Join-Path $repo 'scripts/build_and_test.ps1'
    powershell -NoProfile -ExecutionPolicy Bypass -File $script
    if ($LASTEXITCODE -ne 0) { throw "build_and_test.ps1 failed" }
    Write-Host "VALIDATION_OK"
  }
  'handoff-template' {
    $out = Join-Path $repo "docs/handoffs/$Task.md"
    @(
      "# Handoff - $Task",
      "",
      "- Agent: $Agent",
      "- Branch: $branch",
      "- Base: $Base",
      "- Commit: <hash>",
      "",
      "## Scope",
      "- ",
      "",
      "## Validation",
      "- cargo test: ",
      "- scripts/build_and_test.ps1 (LV1_EXE=<local read-only>): ",
      "",
      "## Limits / blocked",
      "- "
    ) | Set-Content -Encoding UTF8 $out
    Write-Host "WROTE $out"
  }
}

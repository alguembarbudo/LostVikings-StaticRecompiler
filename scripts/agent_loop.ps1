param(
  [Parameter(Mandatory=$true)][string]$Task,
  [string]$Agent = 'local-agent',
  [string]$Base = 'feat/guest-state-segmented-runtime',
  [string]$WorkerCmd = '', # command to run inside worktree; receives prompt path as {PROMPT} and task as {TASK}
  [string]$AllowedFiles = '<fill>',
  [string]$Goal = '<fill>',
  [switch]$DryRun
)

$ErrorActionPreference = 'Stop'
function Run($cmd) { Write-Host ">> $cmd"; if (-not $DryRun) { Invoke-Expression $cmd; if ($LASTEXITCODE -ne 0) { throw "command failed: $cmd" } } }

$repo = (git rev-parse --show-toplevel).Trim()
$ts = Get-Date -Format 'yyyyMMdd-HHmmss'
$lock = Join-Path $repo "docs/locks/$Task.lock"
$branch = "agent/$Agent-$Task"
$wt = Join-Path (Split-Path $repo -Parent) "wt-$Agent-$Task"
$prompt = Join-Path $repo "out/prompts/$Task.prompt.txt"

if (Test-Path $lock) { throw "Lock exists: $lock (task already claimed)" }
New-Item -ItemType Directory -Force -Path (Split-Path $lock -Parent) | Out-Null
New-Item -ItemType Directory -Force -Path (Split-Path $prompt -Parent) | Out-Null

$promptText = @"
Repo: $repo
Base branch: $Base (PR #3). NEVER touch main. No rebase/reset/clean/stash/rewrite history.
Task: $Goal
Allowed files: $AllowedFiles
Forbidden: edit original exe/ROM/DAT/assets/generated binaries; hardcode machine paths; fake 0x201 timing/IRQ semantics; silent fallbacks.
Validation required:
  cargo test
  powershell -NoProfile -ExecutionPolicy Bypass -File scripts/build_and_test.ps1  (set LV1_EXE to local read-only exe)
Deliver: small commits + docs/handoffs/$Task.md (status/branch/commit/commands/results/limits). Update docs/STATUS.md only if validated state changed.
If not provable, stop and document the block.
"@
$promptText | Set-Content -Encoding UTF8 $prompt
Write-Host "PROMPT_WRITTEN $prompt"

$lockText = @("task: $Task","agent: $Agent","date: $(Get-Date -Format o)","branch: $branch","base: $Base","scope: $AllowedFiles")
if (-not $DryRun) {
  $lockText | Set-Content -Encoding UTF8 $lock
  Run "git add -- `"docs/locks/$Task.lock`""
  Run "git commit -m `"chore: lock $Task`""
  Run "git push origin HEAD"
} else {
  Write-Host "DRYRUN lock would be: $lock"
}

Run "git worktree add `"$wt`" -b `"$branch`" `"$Base`""
Write-Host "WORKTREE_READY $wt"

if ($WorkerCmd -ne '') {
  $cmd = $WorkerCmd.Replace('{PROMPT}', $prompt).Replace('{TASK}', $Task).Replace('{WORKTREE}', $wt)
  Write-Host "RUN_WORKER $cmd"
  if (-not $DryRun) {
    Push-Location $wt
    try {
      # Run via cmd.exe so '<' redirection works on Windows.
      cmd.exe /c $cmd
      if ($LASTEXITCODE -ne 0) { throw "worker failed" }
    }
    finally { Pop-Location }
  }
} else {
  Write-Host "NO_WORKER_CMD: worktree created. Run your agent manually in $wt with prompt $prompt"
}

Write-Host "NEXT_VALIDATE:"
Write-Host "  cd `"$wt`""
Write-Host "  cargo test"
Write-Host "  powershell -NoProfile -ExecutionPolicy Bypass -File scripts/build_and_test.ps1"
Write-Host "THEN_COMMIT_AND_PUSH:"
Write-Host "  git push -u origin $branch"

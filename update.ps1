param([string]$Action = "update")
$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot
$data = "$env:USERPROFILE\.studytui"; $bk = "$env:USERPROFILE\.studytui-backups"
$bin = "$env:USERPROFILE\.cargo\bin\studytui.exe"
# Windows cannot overwrite a running program, but it can rename it
function Move-Bin { if (Test-Path $bin) { Remove-Item "$bin.old" -Force -ErrorAction SilentlyContinue; Move-Item $bin "$bin.old" -Force } }
if ($Action -eq "update") {
  $b = "$bk\$(Get-Date -Format yyyyMMdd-HHmmss)"; New-Item -ItemType Directory -Force $b | Out-Null
  Copy-Item $data "$b\data" -Recurse
  if (Test-Path $bin) { Copy-Item $bin "$b\studytui.exe" }
  Write-Host "Backup saved in $b"
  git pull --ff-only; if ($LASTEXITCODE -ne 0) { exit 1 }
  Move-Bin
  cargo install --path studytui --force
  if ($LASTEXITCODE -ne 0) { if (Test-Path "$bin.old") { Move-Item "$bin.old" $bin -Force }; exit 1 }
  New-Item -ItemType Directory -Force "$data\plugins" | Out-Null
  foreach ($d in "core","extra","study","planning","utils") { Copy-Item "studytui-plugins\$d" "$data\plugins" -Recurse -Force }
} elseif ($Action -eq "revert") {
  $b = Get-ChildItem $bk -Directory -Filter "2*" | Sort-Object Name | Select-Object -Last 1
  if (-not $b) { Write-Host "No backup found"; exit 1 }
  Remove-Item "$bk\before-revert" -Recurse -Force -ErrorAction SilentlyContinue
  Move-Item $data "$bk\before-revert"
  Copy-Item "$($b.FullName)\data" $data -Recurse
  if (Test-Path "$($b.FullName)\studytui.exe") { Move-Bin; Copy-Item "$($b.FullName)\studytui.exe" $bin }
  Write-Host "Restored $($b.Name)"
} elseif ($Action -eq "clean") {
  Remove-Item $bk -Recurse -Force -ErrorAction SilentlyContinue; Write-Host "Backups deleted"
} else { Write-Host "usage: update.ps1 [update|revert|clean]"; exit 1 }

$dest = Join-Path $env:USERPROFILE ".studytui\plugins"
New-Item -ItemType Directory -Force $dest | Out-Null
Remove-Item "$dest\*.lua" -ErrorAction SilentlyContinue
foreach ($d in "core","extra","study","planning","utils") { Copy-Item -Recurse -Force (Join-Path $PSScriptRoot $d) $dest }
Write-Host "Plugins installed. Restart studytui."

cargo install --path $PSScriptRoot --force
if ($LASTEXITCODE -eq 0) { Write-Host "Done. Open a new terminal and run: studytui" }

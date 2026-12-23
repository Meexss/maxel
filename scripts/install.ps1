$ErrorActionPreference = "Stop"
$Repo = "Meexss/maxel"
$InstallDir = Join-Path $env:LOCALAPPDATA "Programs\maxel"
New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null

$rel = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases/latest" -Headers @{"User-Agent"="MaxelInstaller"}
$asset = $rel.assets | Where-Object { $_.name -eq "maxel-windows-x86_64.exe" }
if (-not $asset) {
    throw "Prebuilt Windows binary not found in release $($rel.tag_name). Build with: cargo install --git https://github.com/$Repo"
}

$dest = Join-Path $InstallDir "maxel.exe"
Write-Host "Downloading Maxel $($rel.tag_name)..." -ForegroundColor Cyan
Invoke-WebRequest -Uri $asset.browser_download_url -OutFile $dest -UseBasicParsing

$userPath = [Environment]::GetEnvironmentVariable("Path", "User")
if ($userPath -notlike "*$InstallDir*") {
    [Environment]::SetEnvironmentVariable("Path", "$userPath;$InstallDir", "User")
    Write-Host "Added $InstallDir to user PATH (restart your terminal to use `maxel`)." -ForegroundColor Yellow
}

Write-Host "Installed Maxel to $dest" -ForegroundColor Green
Write-Host "Try: maxel init my-site && maxel dev my-site\app.maxel"

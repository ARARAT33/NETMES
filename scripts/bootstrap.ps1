$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
Set-Location $Root

if (-not (Get-Command git -ErrorAction SilentlyContinue)) {
    throw "Git is required. Install Git for Windows and reopen PowerShell."
}

if (-not (Test-Path ".gitmodules")) {
    throw ".gitmodules is missing; this is not a complete NETMES checkout."
}

Write-Host "[NETMES] Initializing official Telegram Desktop source..."
git submodule sync --recursive
if ($LASTEXITCODE -ne 0) { throw "git submodule sync failed." }

git submodule update --init --recursive --depth 1
if ($LASTEXITCODE -ne 0) { throw "git submodule update failed." }

$Upstream = Join-Path $Root "upstream/telegram-desktop"
$Required = @(
    "README.md",
    "LICENSE",
    "Telegram/CMakeLists.txt",
    "Telegram/build/prepare/win.bat"
)

foreach ($RelativePath in $Required) {
    if (-not (Test-Path (Join-Path $Upstream $RelativePath))) {
        throw "Upstream source is incomplete: $RelativePath"
    }
}

$Python = Get-Command py -ErrorAction SilentlyContinue
if ($Python) {
    py -3 scripts/apply-netmes-branding.py
} else {
    python scripts/apply-netmes-branding.py
}
if ($LASTEXITCODE -ne 0) { throw "NETMES branding patch failed." }

$Revision = git -C $Upstream rev-parse HEAD
Write-Host "[NETMES] Upstream source ready at $Revision with NETMES branding applied."
Write-Host "Next: follow upstream/telegram-desktop/docs/building-win.md."

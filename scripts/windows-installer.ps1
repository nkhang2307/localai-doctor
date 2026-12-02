param(
    [Parameter(Mandatory=$true)][ValidateSet('x64','arm64')][string]$Arch,
    [Parameter(Mandatory=$true)][string]$PortableZip,
    [string]$Output = 'dist'
)
$ErrorActionPreference = 'Stop'
$Root = (Resolve-Path "$PSScriptRoot/..").Path
$Version = (Get-Content "$Root/Cargo.toml" | Select-String '^version = "([0-9.]+)"' | Select-Object -First 1).Matches[0].Groups[1].Value
$Output = (New-Item -ItemType Directory -Path $Output -Force).FullName
$Iscc = (Get-Command ISCC.exe -ErrorAction SilentlyContinue).Source
if (-not $Iscc) { $Iscc = "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe" }
if (-not (Test-Path $Iscc)) { throw 'Install Inno Setup 6.3+ before packaging.' }
$Temp = Join-Path ([System.IO.Path]::GetTempPath()) ([guid]::NewGuid().ToString())
try {
    Expand-Archive -LiteralPath $PortableZip -DestinationPath $Temp
    $Source = Join-Path $Temp 'LocalAI-Doctor'
    & $Iscc "/DAppVersion=$Version" "/DAppArch=$Arch" "/DSourcePath=$Source" "/DOutputPath=$Output" "$Root/packaging/windows.iss"
    if ($LASTEXITCODE -ne 0) { throw "ISCC failed with code $LASTEXITCODE" }
    if (-not (Test-Path "$Output/localai-doctor-windows-$Arch-setup.exe")) { throw 'Installer missing' }
} finally { if (Test-Path $Temp) { Remove-Item -Recurse -Force $Temp } }

<#
  Packs the built Dovetally.exe (src-tauri, one per architecture) into the
  MSIX bundle the Microsoft Store takes. Runs on Windows (GitHub Actions
  windows.yml): MakeAppx comes with the Windows SDK.

  Output in -OutDir:
    Dovetally_<version>.msixbundle   the bundle (x64 + arm64)
    Dovetally_<version>.msixupload   the same, as Partner Center / msstore expect
    msix\Dovetally_<version>_<arch>.msix  one package per architecture (the smoke test installs x64)

  The Store signs the packages; nothing here is signed.
#>
param(
  [Parameter(Mandatory)] [string] $Version,            # 1.2.3 (becomes 1.2.3.0: the Store needs revision 0)
  [Parameter(Mandatory)] [string] $IdentityName,       # Partner Center → Product identity → Package/Identity/Name
  [Parameter(Mandatory)] [string] $Publisher,          # ... → Package/Identity/Publisher (CN=...)
  [Parameter(Mandatory)] [string] $PublisherDisplayName,
  [string] $OutDir = "dist-msix"
)
$ErrorActionPreference = "Stop"
$root = Resolve-Path "$PSScriptRoot\..\.."

if ($Version -notmatch '^\d+\.\d+\.\d+$') { throw "Version must look like 1.2.3, not '$Version'." }
$packageVersion = "$Version.0"

$sdk = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\10.*\x64\makeappx.exe" |
  Sort-Object FullName | Select-Object -Last 1
if (-not $sdk) { throw "MakeAppx.exe not found: install the Windows 10/11 SDK." }
$makeappx = $sdk.FullName

$out = New-Item -ItemType Directory -Force -Path $OutDir
$packages = New-Item -ItemType Directory -Force -Path (Join-Path $out "msix")
Get-ChildItem $packages -Filter *.msix | Remove-Item

$manifest = Get-Content -Raw "$PSScriptRoot\AppxManifest.xml.in"
$escape = { param($s) [System.Security.SecurityElement]::Escape($s) }
$assets = "Square44x44Logo", "Square71x71Logo", "Square150x150Logo", "StoreLogo"
$targets = @{ x64 = "x86_64-pc-windows-msvc"; arm64 = "aarch64-pc-windows-msvc" }

$built = 0
foreach ($arch in "x64", "arm64") {
  $exe = Join-Path $root "src-tauri\target\$($targets[$arch])\release\dovetally.exe"
  if (-not (Test-Path $exe)) { Write-Host "No $arch build ($exe); skipping."; continue }

  $stage = Join-Path $out "stage-$arch"
  Remove-Item -Recurse -Force $stage -ErrorAction SilentlyContinue
  New-Item -ItemType Directory -Force -Path "$stage\Assets" | Out-Null
  Copy-Item $exe $stage
  foreach ($a in $assets) { Copy-Item (Join-Path $root "src-tauri\icons\$a.png") "$stage\Assets\" }
  # The notification chimes, next to the exe (the app's resource folder).
  New-Item -ItemType Directory -Force -Path "$stage\sounds" | Out-Null
  Copy-Item (Join-Path $root "src-tauri\sounds\*.wav") "$stage\sounds\"

  $manifest.
    Replace("@IDENTITY_NAME@", (& $escape $IdentityName)).
    Replace("@PUBLISHER@", (& $escape $Publisher)).
    Replace("@PUBLISHER_DISPLAY_NAME@", (& $escape $PublisherDisplayName)).
    Replace("@VERSION@", $packageVersion).
    Replace("@ARCH@", $arch) | Set-Content -Encoding UTF8 "$stage\AppxManifest.xml"

  & $makeappx pack /o /d $stage /p (Join-Path $packages "Dovetally_${packageVersion}_$arch.msix")
  if ($LASTEXITCODE -ne 0) { throw "MakeAppx pack failed for $arch." }
  $built++
}
if ($built -eq 0) { throw "No dovetally.exe was built." }

$bundle = Join-Path $out "Dovetally_$packageVersion.msixbundle"
& $makeappx bundle /o /d $packages /p $bundle /bv $packageVersion
if ($LASTEXITCODE -ne 0) { throw "MakeAppx bundle failed." }

# An .msixupload is a zip holding the bundle.
$zip = Join-Path $out "Dovetally_$packageVersion.zip"
Compress-Archive -Force -Path $bundle -DestinationPath $zip
Move-Item -Force $zip (Join-Path $out "Dovetally_$packageVersion.msixupload")

Write-Host "Built $built package(s), bundle and upload in $out"
